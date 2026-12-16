// Deobfuscate Blizzard anti-disassembly traps (complementary Jcc pairs and
// constant-flag always-taken Jccs) inside target functions and re-decompile.
//
// Usage (headless):
//   analyzeHeadless <projDir> <projName> -process <program> -noanalysis \
//     -scriptPath scripts/ghidra \
//     -postScript DeobfuscateAndDecompile.java <outDir> <list.tsv> \
//       [timeoutSecs] [maxInstructions] [maxPayloadMB]

import ghidra.app.cmd.disassemble.DisassembleCommand;
import ghidra.app.cmd.function.CreateFunctionCmd;
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileOptions;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.address.AddressSet;
import ghidra.program.model.listing.CodeUnit;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.listing.Listing;
import ghidra.program.model.mem.Memory;

import java.io.BufferedReader;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStreamReader;
import java.io.OutputStreamWriter;
import java.io.Writer;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

public class DeobfuscateAndDecompile extends GhidraScript {

    private static final int MAX_PASSES = 24;
    private static final int MAX_VISITED = 30000;

    private static final class JccInfo {
        final long addr;
        final int len;
        final int op; // 0..15 condition code (x86 70+op / 0f 80+op)
        final long target;

        JccInfo(long addr, int len, int op, long target) {
            this.addr = addr;
            this.len = len;
            this.op = op;
            this.target = target;
        }
    }

    private static final class ChainResult {
        final int patched;
        final long finalTarget;

        ChainResult(int patched, long finalTarget) {
            this.patched = patched;
            this.finalTarget = finalTarget;
        }
    }

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        File outRoot = new File(args[0]);
        File listFile = new File(args[1]);
        int timeout = args.length > 2 ? Integer.parseInt(args[2]) : 120;
        int maxInstructions = args.length > 3 ? Integer.parseInt(args[3]) : 1000000;
        int maxPayloadMB = args.length > 4 ? Integer.parseInt(args[4]) : 128;

        File cleanDir = new File(outRoot, "clean");
        File warnDir = new File(outRoot, "warning");
        File garbageDir = new File(outRoot, "garbage");
        cleanDir.mkdirs();
        warnDir.mkdirs();
        garbageDir.mkdirs();

        DecompileOptions options = new DecompileOptions();
        options.setDefaultTimeout(timeout);
        options.setMaxInstructions(maxInstructions);
        options.setMaxPayloadMBytes(maxPayloadMB);

        DecompInterface ifc = new DecompInterface();
        ifc.setOptions(options);
        if (!ifc.openProgram(currentProgram)) {
            throw new RuntimeException("decompiler open failed");
        }

        List<String[]> targets = new ArrayList<>();
        try (BufferedReader r = new BufferedReader(
                new InputStreamReader(new FileInputStream(listFile), "UTF-8"))) {
            String line;
            while ((line = r.readLine()) != null) {
                line = line.trim();
                if (line.isEmpty() || line.startsWith("address\t") || line.startsWith("file\t")) {
                    continue;
                }
                String[] cols = line.split("\t");
                String hex = cols[0].trim();
                if (hex.startsWith("0x") || hex.startsWith("0X")) {
                    hex = hex.substring(2);
                }
                String name = cols.length > 1 ? cols[1].trim() : ("FUN_" + hex);
                targets.add(new String[]{hex, name});
            }
        }

        File resultsFile = new File(outRoot, "results.tsv");
        int nClean = 0, nWarn = 0, nGarbage = 0, nFail = 0;

        try (Writer resOut = new OutputStreamWriter(new FileOutputStream(resultsFile), "UTF-8")) {
            resOut.write("address\tname\tpatches\tstatus\tsize\tfile\tdetail\n");
            for (String[] row : targets) {
                if (monitor.isCancelled()) {
                    break;
                }
                String hex = row[0];
                long entryVal = Long.parseUnsignedLong(hex, 16);
                Address entry = toAddr(entryVal);
                String safeName = row[1].replaceAll("[^A-Za-z0-9_.-]", "_");
                if (safeName.isEmpty()) {
                    safeName = "FUN_" + hex;
                }

                int totalPatches = 0;
                String origName = safeName;
                Function existingF = getFunctionAt(entry);
                if (existingF != null) {
                    origName = existingF.getName();
                }
                int txId = currentProgram.startTransaction("Deobfuscate " + hex);
                try {
                    if (existingF != null) {
                        AddressSet oldBody = new AddressSet(existingF.getBody());
                        for (var r : oldBody) {
                            currentProgram.getListing().clearCodeUnits(r.getMinAddress(), r.getMaxAddress(), false);
                        }
                    }
                    for (int pass = 0; pass < MAX_PASSES; pass++) {
                        int patched = runDeobfPass(entryVal);
                        totalPatches += patched;
                        if (patched == 0) {
                            break;
                        }
                    }
                    // Final clean disassembly pass from entry; wipe dead stale instructions in old body
                    Set<Long> finalReachable = new HashSet<>();
                    collectReachable(entryVal, finalReachable);
                    Function f = getFunctionAt(entry);
                    if (f == null) {
                        CreateFunctionCmd cmd = new CreateFunctionCmd(entry);
                        cmd.applyTo(currentProgram, monitor);
                        f = getFunctionAt(entry);
                    } else {
                        AddressSet bodyCopy = new AddressSet(f.getBody());
                        var insnIter = currentProgram.getListing().getInstructions(bodyCopy, true);
                        List<Address[]> toClear = new ArrayList<>();
                        while (insnIter.hasNext()) {
                            Instruction stale = insnIter.next();
                            if (!finalReachable.contains(stale.getMinAddress().getOffset())) {
                                toClear.add(new Address[]{stale.getMinAddress(), stale.getMaxAddress()});
                            }
                        }
                        for (Address[] span : toClear) {
                            currentProgram.getListing().clearCodeUnits(span[0], span[1], false);
                        }
                        CreateFunctionCmd.fixupFunctionBody(currentProgram, f, monitor);
                    }
                    if (f != null && !origName.equals(f.getName()) && !origName.startsWith("FUN_")) {
                        f.setName(origName, ghidra.program.model.symbol.SourceType.IMPORTED);
                    }
                    currentProgram.endTransaction(txId, true);
                } catch (Exception e) {
                    currentProgram.endTransaction(txId, false);
                    nFail++;
                    resOut.write("0x" + hex + "\t" + safeName + "\t" + totalPatches
                            + "\tfailed\t0\t\ttx error: " + sanitizeMsg(e.getMessage()) + "\n");
                    continue;
                }

                Function f = getFunctionAt(entry);
                if (f == null) {
                    nFail++;
                    resOut.write("0x" + hex + "\t" + safeName + "\t" + totalPatches
                            + "\tfailed\t0\t\tno function at entry\n");
                    continue;
                }
                long bodySize = f.getBody().getNumAddresses();
                String fname = String.format("%08x_%s.c", entryVal, f.getName().replaceAll("[^A-Za-z0-9_.-]", "_"));

                DecompileResults res = ifc.decompileFunction(f, timeout, monitor);
                if (res == null || !res.decompileCompleted() || res.getDecompiledFunction() == null) {
                    nFail++;
                    String msg = res == null ? "null result" : sanitizeMsg(res.getErrorMessage());
                    resOut.write("0x" + hex + "\t" + safeName + "\t" + totalPatches
                            + "\tfailed\t" + bodySize + "\t\t" + msg + "\n");
                    println("DEOBF failed 0x" + hex + " patches=" + totalPatches + " :: " + msg);
                    continue;
                }

                String cCode = res.getDecompiledFunction().getC();
                String bucket;
                File destDir;
                if (cCode.contains("halt_baddata")) {
                    bucket = "garbage";
                    destDir = garbageDir;
                    nGarbage++;
                } else if (cCode.contains("Control flow encountered bad instruction data")) {
                    bucket = "warning";
                    destDir = warnDir;
                    nWarn++;
                } else {
                    bucket = "clean";
                    destDir = cleanDir;
                    nClean++;
                }

                File outFile = new File(destDir, fname);
                try (Writer cw = new OutputStreamWriter(new FileOutputStream(outFile), "UTF-8")) {
                    cw.write("// " + f.getEntryPoint() + " " + f.getName()
                            + " size=" + bodySize + " patches=" + totalPatches + "\n");
                    cw.write(cCode);
                }
                resOut.write("0x" + hex + "\t" + f.getName() + "\t" + totalPatches
                        + "\t" + bucket + "\t" + bodySize + "\t" + bucket + "/" + fname + "\tok\n");
                println("DEOBF " + bucket + " 0x" + hex + " size=" + bodySize + " patches=" + totalPatches);
            }
        }
        ifc.dispose();
        println(String.format("DEOBF SUMMARY clean=%d warning=%d garbage=%d failed=%d",
                nClean, nWarn, nGarbage, nFail));
    }

    private int runDeobfPass(long entryVal) throws Exception {
        Memory mem = currentProgram.getMemory();
        Listing listing = currentProgram.getListing();
        long minAddr = 0x00401000L;
        long maxAddr = 0x00900000L;

        ArrayDeque<Long> work = new ArrayDeque<>();
        Set<Long> visited = new HashSet<>();
        work.add(entryVal);
        int patches = 0;

        while (!work.isEmpty() && visited.size() < MAX_VISITED) {
            long cur = work.poll();
            if (cur < minAddr || cur > maxAddr || !visited.add(cur)) {
                continue;
            }
            Address a = toAddr(cur);
            Instruction insn = listing.getInstructionAt(a);
            if (insn == null) {
                clearAndDisassemble(a, 16);
                insn = listing.getInstructionAt(a);
            }
            if (insn == null) {
                continue;
            }

            // Check pattern 1 & pattern 2 starting at `cur`
            int patchedLen = tryPatchOpaqueAt(mem, listing, cur);
            if (patchedLen > 0) {
                patches++;
                // Re-read the newly patched jmp instruction at `cur`
                insn = listing.getInstructionAt(a);
                if (insn == null) {
                    continue;
                }
            }

            long nextSeq = cur + insn.getLength();
            byte[] opBytes = new byte[Math.min(16, insn.getLength())];
            mem.getBytes(a, opBytes);
            int b0 = opBytes[0] & 0xFF;

            // Follow unconditional / conditional jumps & calls locally, skip following ret/jmp fallthrough
            JccInfo jcc = decodeJcc(mem, cur);
            if (jcc != null) {
                work.add(jcc.target);
                work.add(nextSeq);
            } else if (b0 == 0xEB && opBytes.length >= 2) {
                long t = cur + 2 + (byte) opBytes[1];
                work.add(t);
            } else if (b0 == 0xE9 && opBytes.length >= 5) {
                int rel = ((opBytes[1] & 0xFF))
                        | ((opBytes[2] & 0xFF) << 8)
                        | ((opBytes[3] & 0xFF) << 16)
                        | (opBytes[4] << 24);
                work.add(cur + 5 + rel);
            } else if (b0 == 0xC3 || b0 == 0xC2 || b0 == 0xCB || b0 == 0xCA || b0 == 0xCF) {
                // ret: stop sequential walk
            } else if (insn.getFlowType().isJump() && !insn.getFlowType().isConditional()) {
                for (Address dst : insn.getFlows()) {
                    work.add(dst.getOffset());
                }
            } else {
                // Normal instruction or call: walk sequential next (plus switch targets within range)
                work.add(nextSeq);
            }
        }
        // No-op clear block bug guard: wait we don't want clearCodeUnits(min, max) across gaps!
        return patches;
    }

    private void collectReachable(long entryVal, Set<Long> visited) throws Exception {
        Listing listing = currentProgram.getListing();
        Memory mem = currentProgram.getMemory();
        ArrayDeque<Long> work = new ArrayDeque<>();
        work.add(entryVal);
        while (!work.isEmpty() && visited.size() < MAX_VISITED) {
            long cur = work.poll();
            if (cur < 0x00401000L || cur > 0x00900000L || !visited.add(cur)) continue;
            Address a = toAddr(cur);
            Instruction insn = listing.getInstructionAt(a);
            if (insn == null) {
                clearAndDisassemble(a, 16);
                insn = listing.getInstructionAt(a);
            }
            if (insn == null) continue;
            byte[] opBytes = new byte[Math.min(16, insn.getLength())];
            mem.getBytes(a, opBytes);
            int b0 = opBytes[0] & 0xFF;
            if (b0 == 0xEB && opBytes.length >= 2) {
                work.add(cur + 2 + (byte) opBytes[1]);
            } else if (b0 == 0xE9 && opBytes.length >= 5) {
                int rel = ((opBytes[1] & 0xFF)) | ((opBytes[2] & 0xFF) << 8)
                        | ((opBytes[3] & 0xFF) << 16) | (opBytes[4] << 24);
                work.add(cur + 5 + rel);
            } else if (b0 == 0xC3 || b0 == 0xC2 || b0 == 0xCB || b0 == 0xCA || b0 == 0xCF) {
                // ret
            } else if (insn.getFlowType().isJump()) {
                for (Address dst : insn.getFlows()) work.add(dst.getOffset());
                if (insn.getFlowType().isConditional()) work.add(cur + insn.getLength());
            } else {
                work.add(cur + insn.getLength());
            }
        }
    }

    private void clearAndDisassemble(Address addr, int bytes) throws Exception {
        Listing listing = currentProgram.getListing();
        Address end = addr.add(Math.max(1, bytes) - 1);
        CodeUnit existing = listing.getCodeUnitContaining(addr);
        if (existing != null && existing.getMinAddress().compareTo(addr) < 0) {
            listing.clearCodeUnits(existing.getMinAddress(), existing.getMaxAddress(), false);
        }
        listing.clearCodeUnits(addr, end, false);
        DisassembleCommand dcmd = new DisassembleCommand(addr, new AddressSet(addr, end), true);
        dcmd.applyTo(currentProgram, monitor);
    }

    private int tryPatchOpaqueAt(Memory mem, Listing listing, long cur) throws Exception {
        // 1) Complementary Jcc pair: Jcc1 T1; [0..4 flag-safe nops]; J!cc1 T2
        //    If T1 == T2 -> patch Jcc1 to jmp T1.
        //    If T1 != T2 -> patch Jcc2 to jmp T2 AND walk chains along T1 (cc1 true)
        //    and T2 (!cc1 true) so split-Jcc Blizzard chains are also eliminated.
        JccInfo first = decodeJcc(mem, cur);
        if (first != null) {
            long probe = cur + first.len;
            for (int skip = 0; skip <= 4; skip++) {
                JccInfo second = decodeJcc(mem, probe);
                if (second != null && (second.op == (first.op ^ 1))) {
                    if (second.target == first.target) {
                        patchToJmp(mem, first.addr, first.len, first.target);
                        ChainResult cr = patchSameCcChain(mem, first.target, first.op);
                        return first.len + cr.patched;
                    } else {
                        ChainResult cr1 = patchSameCcChain(mem, first.target, first.op);
                        ChainResult cr2 = patchSameCcChain(mem, second.target, second.op);
                        if (cr1.finalTarget == cr2.finalTarget
                                && canPatchDirect(first.addr, first.len, cr1.finalTarget)) {
                            patchToJmp(mem, first.addr, first.len, cr1.finalTarget);
                            return first.len + cr1.patched + cr2.patched;
                        }
                        patchToJmp(mem, second.addr, second.len, second.target);
                        return second.len + cr1.patched + cr2.patched;
                    }
                }
                int nopLen = flagSafeInsnLen(mem, probe);
                if (nopLen <= 0) {
                    break;
                }
                probe += nopLen;
            }
        }

        // 2) Constant-flag producer at `cur`; [flag-safe nops or unconditional jmps]; always-taken Jcc T
        int kind = flagProducerKind(mem, cur);
        if (kind != 0) {
            int prodLen = insnByteLenSafe(mem, listing, cur);
            if (prodLen > 0) {
                long probe = cur + prodLen;
                int jmpHops = 0;
                for (int skip = 0; skip <= 6; skip++) {
                    JccInfo j = decodeJcc(mem, probe);
                    if (j != null && isAlwaysTakenFor(kind, j.op)) {
                        patchToJmp(mem, j.addr, j.len, j.target);
                        return j.len;
                    }
                    Long jmpTarget = decodeUncondJmpTarget(mem, probe);
                    if (jmpTarget != null && jmpHops < 4) {
                        probe = jmpTarget;
                        jmpHops++;
                        continue;
                    }
                    int nopLen = flagSafeInsnLen(mem, probe);
                    if (nopLen <= 0) {
                        break;
                    }
                    probe += nopLen;
                }
            }
        }
        return 0;
    }

    // Kinds:
    // 1: CF=0, OF=0, SF/ZF unknown (clc alone sets CF=0; xor/or/add/sub r,0 sets CF=0, OF=0)
    // 2: CF=0 only (clc)
    // 3: CF=1 only (stc)
    // 4: cmp r,r (ZF=1, CF=0, OF=0, SF=0)
    private int flagProducerKind(Memory mem, long addr) {
        byte[] b = readBytesSafe(mem, addr, 6);
        if (b == null) {
            return 0;
        }
        int b0 = b[0] & 0xFF;
        int b1 = b[1] & 0xFF;
        int b2 = b[2] & 0xFF;
        if (b0 == 0xF8) { // clc
            return 2;
        }
        if (b0 == 0xF9) { // stc
            return 3;
        }
        // Short AL imm8 forms: add/or/sub/xor al,0 (CF=0, OF=0), and/test al,imm8
        if ((b0 == 0x04 || b0 == 0x0C || b0 == 0x2C || b0 == 0x34) && b1 == 0x00) {
            return 1;
        }
        if (b0 == 0x24 || b0 == 0xA8) {
            return 1;
        }
        // Short EAX imm32 forms: add/or/sub/xor eax,0; and/test eax,imm32
        if ((b0 == 0x05 || b0 == 0x0D || b0 == 0x2D || b0 == 0x35)
                && b.length >= 5 && b[1] == 0 && b[2] == 0 && b[3] == 0 && b[4] == 0) {
            return 1;
        }
        if ((b0 == 0x25 || b0 == 0xA9) && b.length >= 5) {
            return 1;
        }
        // xor/or/add/sub r8, 0 or and r8, imm8 -> 80 /4(e0..e7) /6(f0..f7) /1(c8..cf) /0(c0..c7) /5(e8..ef)
        if (b0 == 0x80 && b.length >= 3) {
            if (b1 >= 0xE0 && b1 <= 0xE7) {
                return 1;
            }
            if (b2 == 0x00 && ((b1 >= 0xF0 && b1 <= 0xF7)
                    || (b1 >= 0xC8 && b1 <= 0xCF)
                    || (b1 >= 0xC0 && b1 <= 0xC7)
                    || (b1 >= 0xE8 && b1 <= 0xEF))) {
                return 1;
            }
        }
        // xor/or/add/sub r32, 0 or and r32, imm8 -> 83
        if (b0 == 0x83 && b.length >= 3) {
            if (b1 >= 0xE0 && b1 <= 0xE7) {
                return 1;
            }
            if (b2 == 0x00 && ((b1 >= 0xF0 && b1 <= 0xF7)
                    || (b1 >= 0xC8 && b1 <= 0xCF)
                    || (b1 >= 0xC0 && b1 <= 0xC7)
                    || (b1 >= 0xE8 && b1 <= 0xEF))) {
                return 1;
            }
        }
        // 81 /4 (and r32, imm32) or /0/1/5/6 with imm32 == 0
        if (b0 == 0x81 && b.length >= 6) {
            if (b1 >= 0xE0 && b1 <= 0xE7) {
                return 1;
            }
            if (b[2] == 0 && b[3] == 0 && b[4] == 0 && b[5] == 0
                    && ((b1 >= 0xF0 && b1 <= 0xF7)
                    || (b1 >= 0xC8 && b1 <= 0xCF)
                    || (b1 >= 0xC0 && b1 <= 0xC7)
                    || (b1 >= 0xE8 && b1 <= 0xEF))) {
                return 1;
            }
        }
        // test r8, imm8 (F6 /0) or test r32, imm32 (F7 /0)
        if (b0 == 0xF6 && b.length >= 3 && b1 >= 0xC0 && b1 <= 0xC7) {
            return 1;
        }
        if (b0 == 0xF7 && b.length >= 6 && b1 >= 0xC0 && b1 <= 0xC7) {
            return 1;
        }
        // Register-register and/or (mod=11): clears CF=0, OF=0
        if ((b0 == 0x20 || b0 == 0x21 || b0 == 0x22 || b0 == 0x23
                || b0 == 0x08 || b0 == 0x09 || b0 == 0x0A || b0 == 0x0B)
                && (b1 & 0xC0) == 0xC0) {
            return 1;
        }
        // cmp r, r -> 38/39/3A/3B with mod=11 and reg==rm ((b1 & 0xC0)==0xC0 && ((b1>>3)&7)==(b1&7))
        if ((b0 == 0x38 || b0 == 0x39 || b0 == 0x3A || b0 == 0x3B)
                && (b1 & 0xC0) == 0xC0 && ((b1 >> 3) & 7) == (b1 & 7)) {
            return 4;
        }
        // xor r, r -> 30/31/32/33 mod=11 reg==rm (ZF=1, CF=0, OF=0, SF=0)
        if ((b0 == 0x30 || b0 == 0x31 || b0 == 0x32 || b0 == 0x33)
                && (b1 & 0xC0) == 0xC0 && ((b1 >> 3) & 7) == (b1 & 7)) {
            return 4;
        }
        // test rA, rB -> 84/85 mod=11 (CF=0, OF=0)
        if ((b0 == 0x84 || b0 == 0x85) && (b1 & 0xC0) == 0xC0) {
            return 1;
        }
        return 0;
    }

    private boolean isAlwaysTakenFor(int kind, int cc) {
        // x86 cc: 0=jo, 1=jno, 2=jb(jc), 3=jae(jnc), 4=je(jz), 5=jne, 6=jbe, 7=ja,
        // 8=js, 9=jns, 10=jp, 11=jnp, 12=jl, 13=jge, 14=jle, 15=jg
        switch (kind) {
            case 1: // CF=0, OF=0
                return cc == 3 || cc == 1;
            case 2: // clc: CF=0
                return cc == 3;
            case 3: // stc: CF=1
                return cc == 2 || cc == 6;
            case 4: // cmp r, r: ZF=1, CF=0, OF=0, SF=0
                return cc == 4 || cc == 3 || cc == 6 || cc == 13 || cc == 14;
            default:
                return false;
        }
    }

    private int insnByteLenSafe(Memory mem, Listing listing, long addr) {
        Instruction insn = listing.getInstructionAt(toAddr(addr));
        if (insn != null) {
            return insn.getLength();
        }
        byte[] b = readBytesSafe(mem, addr, 6);
        if (b == null) {
            return 0;
        }
        int b0 = b[0] & 0xFF;
        if (b0 == 0xF8 || b0 == 0xF9) return 1;
        if (b0 == 0x04 || b0 == 0x0C || b0 == 0x24 || b0 == 0x2C || b0 == 0x34 || b0 == 0xA8) return 2;
        if (b0 == 0x05 || b0 == 0x0D || b0 == 0x25 || b0 == 0x2D || b0 == 0x35 || b0 == 0xA9) return 5;
        if (b0 == 0x80 || b0 == 0x83 || b0 == 0xF6) return 3;
        if (b0 == 0x81 || b0 == 0xF7) return 6;
        if (b0 == 0x38 || b0 == 0x39 || b0 == 0x3A || b0 == 0x3B
                || b0 == 0x30 || b0 == 0x31 || b0 == 0x32 || b0 == 0x33
                || b0 == 0x20 || b0 == 0x21 || b0 == 0x22 || b0 == 0x23
                || b0 == 0x08 || b0 == 0x09 || b0 == 0x0A || b0 == 0x0B
                || b0 == 0x84 || b0 == 0x85) return 2;
        return 0;
    }

    private boolean canPatchDirect(long addr, int origLen, long target) {
        if (origLen == 6) {
            return true;
        }
        if (origLen == 2) {
            long rel = target - (addr + 2);
            return rel >= -128 && rel <= 127;
        }
        return false;
    }

        // Raw-byte matcher for flag-preserving junk/NOPs Blizzard inserts between trap instructions
        // Wait: add shift-by-0 (C0/C1 <modrm mod=11> 00) and pause (F3 90).
    private ChainResult patchSameCcChain(Memory mem, long startTarget, int ccOp) throws Exception {
        int patched = 0;
        long cursor = startTarget;
        for (int depth = 0; depth < 8; depth++) {
            int skipped = 0;
            while (skipped < 4) {
                Long j = decodeUncondJmpTarget(mem, cursor);
                if (j != null) {
                    cursor = j;
                    skipped++;
                    continue;
                }
                int nl = flagSafeInsnLen(mem, cursor);
                if (nl > 0) {
                    cursor += nl;
                    skipped++;
                    continue;
                }
                break;
            }
            JccInfo nextJcc = decodeJcc(mem, cursor);
            if (nextJcc == null || nextJcc.op != ccOp) {
                break;
            }
            patchToJmp(mem, nextJcc.addr, nextJcc.len, nextJcc.target);
            patched += nextJcc.len;
            cursor = nextJcc.target;
        }
        return new ChainResult(patched, cursor);
    }

    private int flagSafeInsnLen(Memory mem, long addr) {
        byte[] b = readBytesSafe(mem, addr, 7);
        if (b == null) return 0;
        int b0 = b[0] & 0xFF;
        int b1 = b[1] & 0xFF;
        int b2 = b[2] & 0xFF;
        if (b0 == 0x90) return 1; // nop
        if (b0 == 0x66 && b1 == 0x90) return 2; // 66 nop
        if (b0 == 0xF3 && b1 == 0x90) return 2; // pause
        if (b0 == 0xD9 && b1 == 0xD0) return 2; // fnop
        // shift/rotate by 0 preserves all flags: C0/C1 (mod=11) imm8=0
        if ((b0 == 0xC0 || b0 == 0xC1) && (b1 & 0xC0) == 0xC0 && b2 == 0x00) {
            return 3;
        }
        // 0f 1f ... multibyte nop
        if (b0 == 0x0F && b1 == 0x1F) {
            if (b2 == 0x00) return 3;
            if ((b2 & 0xC0) == 0x40 && (b2 & 7) != 4) return 4;
            if ((b2 & 0xC0) == 0x40 && (b2 & 7) == 4) return 5;
            if ((b2 & 0xC0) == 0x80 && (b2 & 7) != 4) return 7;
        }
        // mov r, r (88/89/8A/8B) or xchg r, r (86/87) with same reg: mod=11, reg==rm
        if ((b0 == 0x88 || b0 == 0x89 || b0 == 0x8A || b0 == 0x8B || b0 == 0x86 || b0 == 0x87)
                && (b1 & 0xC0) == 0xC0 && ((b1 >> 3) & 7) == (b1 & 7)) {
            return 2;
        }
        // 8D /r lea r,[r+0]: mod=01 reg==rm (!= esp) disp8=0
        if (b0 == 0x8D && (b1 & 0xC0) == 0x40 && (b1 & 7) != 4 && ((b1 >> 3) & 7) == (b1 & 7) && b2 == 0) {
            return 3;
        }
        return 0;
    }

    private Long decodeUncondJmpTarget(Memory mem, long addr) {
        byte[] b = readBytesSafe(mem, addr, 5);
        if (b == null) return null;
        int b0 = b[0] & 0xFF;
        if (b0 == 0xEB) {
            return addr + 2 + (byte) b[1];
        }
        if (b0 == 0xE9) {
            int rel = ((b[1] & 0xFF))
                    | ((b[2] & 0xFF) << 8)
                    | ((b[3] & 0xFF) << 16)
                    | (b[4] << 24);
            return addr + 5 + rel;
        }
        return null;
    }

    private JccInfo decodeJcc(Memory mem, long addr) {
        byte[] b = readBytesSafe(mem, addr, 6);
        if (b == null) return null;
        int b0 = b[0] & 0xFF;
        if (b0 >= 0x70 && b0 <= 0x7F) {
            long target = addr + 2 + (byte) b[1];
            return new JccInfo(addr, 2, b0 - 0x70, target);
        }
        int b1 = b[1] & 0xFF;
        if (b0 == 0x0F && b1 >= 0x80 && b1 <= 0x8F) {
            int rel = ((b[2] & 0xFF))
                    | ((b[3] & 0xFF) << 8)
                    | ((b[4] & 0xFF) << 16)
                    | (b[5] << 24);
            long target = addr + 6 + rel;
            return new JccInfo(addr, 6, b1 - 0x80, target);
        }
        return null;
    }

    private void patchToJmp(Memory mem, long addr, int origLen, long target) throws Exception {
        byte[] patch;
        if (origLen == 2) {
            long rel = target - (addr + 2);
            if (rel < -128 || rel > 127) {
                return;
            }
            patch = new byte[]{(byte) 0xEB, (byte) rel};
        } else if (origLen == 6) {
            long rel = target - (addr + 5);
            patch = new byte[]{
                (byte) 0xE9,
                (byte) (rel & 0xFF),
                (byte) ((rel >> 8) & 0xFF),
                (byte) ((rel >> 16) & 0xFF),
                (byte) ((rel >> 24) & 0xFF),
                (byte) 0x90
            };
        } else {
            return;
        }
        Address a = toAddr(addr);
        currentProgram.getListing().clearCodeUnits(a, a.add(origLen - 1), false);
        mem.setBytes(a, patch);
        clearAndDisassemble(a, origLen);
        clearAndDisassemble(toAddr(target), 16);
    }

    private byte[] readBytesSafe(Memory mem, long addr, int len) {
        try {
            byte[] buf = new byte[len];
            Arrays.fill(buf, (byte) 0);
            int got = mem.getBytes(toAddr(addr), buf, 0, len);
            return got >= 2 ? buf : null;
        } catch (Exception e) {
            return null;
        }
    }

    private String sanitizeMsg(String s) {
        if (s == null) return "";
        return s.replace('\t', ' ').replace('\n', ' ').replace('\r', ' ');
    }
}
