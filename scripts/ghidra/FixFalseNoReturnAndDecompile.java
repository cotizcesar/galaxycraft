// Clear false NoReturn flags on returning functions and re-decompile target
// functions (read-write on ghidra_deobf so cleared flags persist).
//
// Usage (headless):
//   analyzeHeadless <projDir> <projName> -process <program> -noanalysis \
//     -scriptPath scripts/ghidra \
//     -postScript FixFalseNoReturnAndDecompile.java <outDir> <targets.tsv> \
//       [timeoutSecs] [maxInstructions] [maxPayloadMB]

import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileOptions;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.listing.InstructionIterator;

import java.io.BufferedReader;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStreamReader;
import java.io.OutputStreamWriter;
import java.io.Writer;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

public class FixFalseNoReturnAndDecompile extends GhidraScript {

    // Genuine non-returning helpers (C++ throw, abort, security failure, panic).
    private static final Set<Long> KEEP_NORETURN = new HashSet<>(Arrays.asList(
            0x00aad4a0L, // _CxxThrowException wrapper
            0x00923df0L, // throws via FUN_00aad4a0
            0x005fd610L, // vector<T> too long -> _Xlength_error
            0x00c9474bL, // _invalid_parameter_noinfo_noreturn
            0x00c94768L,
            0x00c841b1L, // _Xlength_error
            0x00c86ba7L  // __report_gsfailure
    ));

    // Verified returning functions erroneously tagged NoReturn in initial analysis.
    private static final Set<Long> FORCE_RETURN = new HashSet<>(Arrays.asList(
            0x0058b640L,
            0x0058b650L,
            0x00576ce0L,
            0x00576e80L,
            0x005b4cd0L,
            0x005b4d20L,
            0x005b4db0L,
            0x005b4e00L,
            0x00538810L,
            0x0053a5b0L,
            0x0053a640L,
            0x0053ae90L,
            0x0053e930L,
            0x0067d6b0L,
            0x00748d40L,
            0x00773180L,
            0x00923e90L,
            0x00924220L,
            0x0093ec70L,
            0x00c86b6eL,
            0x00c87420L,
            0x00c89580L,
            0x00c89b00L,
            0x00c8a080L,
            0x005fdb20L,
            0x0066f800L,
            0x005426e0L,
            0x0063ca40L,
            0x005b5280L,
            0x005a4640L,
            0x0064c480L,
            0x00c6be00L,
            0x0053a470L,
            0x0066f490L,
            0x0093f6c0L
    ));

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        File outRoot = new File(args[0]);
        File listFile = new File(args[1]);
        int timeout = args.length > 2 ? Integer.parseInt(args[2]) : 20;
        int maxInstructions = args.length > 3 ? Integer.parseInt(args[3]) : 1000000;
        int maxPayloadMB = args.length > 4 ? Integer.parseInt(args[4]) : 128;

        File cleanDir = new File(outRoot, "clean");
        File warnDir = new File(outRoot, "warning");
        File failDir = new File(outRoot, "failed");
        cleanDir.mkdirs();
        warnDir.mkdirs();
        failDir.mkdirs();

        // Pass 1: clear false NoReturn flags program-wide in this working copy.
        int cleared = 0;
        int kept = 0;
        int txId = currentProgram.startTransaction("Clear false NoReturn flags");
        try {
            var fm = currentProgram.getFunctionManager();
            var listing = currentProgram.getListing();
            for (Function f : fm.getFunctions(true)) {
                if (!f.hasNoReturn()) {
                    continue;
                }
                long entry = f.getEntryPoint().getOffset();
                if (KEEP_NORETURN.contains(entry)) {
                    kept++;
                    continue;
                }
                boolean shouldClear = FORCE_RETURN.contains(entry);
                if (!shouldClear) {
                    InstructionIterator insns = listing.getInstructions(f.getBody(), true);
                    while (insns.hasNext()) {
                        Instruction insn = insns.next();
                        String m = insn.getMnemonicString();
                        if (m != null && m.toUpperCase().startsWith("RET")) {
                            shouldClear = true;
                            break;
                        }
                    }
                }
                if (shouldClear) {
                    f.setNoReturn(false);
                    cleared++;
                } else {
                    kept++;
                }
            }
            currentProgram.endTransaction(txId, true);
        } catch (Exception e) {
            currentProgram.endTransaction(txId, false);
            throw e;
        }
        println("FixFalseNoReturn pass1: cleared=" + cleared + " kept=" + kept);

        // Pass 2: decompile requested target addresses with fixed NoReturn metadata.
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
        int nClean = 0, nWarn = 0, nFail = 0;

        try (Writer resOut = new OutputStreamWriter(new FileOutputStream(resultsFile), "UTF-8")) {
            resOut.write("address\tname\tstatus\tsize\tnoreturn_warnings\tfile\tdetail\n");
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
                Function f = getFunctionAt(entry);
                if (f == null) {
                    nFail++;
                    resOut.write("0x" + hex + "\t" + safeName + "\tfailed\t0\t0\t\tno function\n");
                    continue;
                }
                long bodySize = f.getBody().getNumAddresses();
                String fname = String.format("%08x_%s.c", entryVal, f.getName().replaceAll("[^A-Za-z0-9_.-]", "_"));

                DecompileResults res = ifc.decompileFunction(f, timeout, monitor);
                if (res == null || !res.decompileCompleted() || res.getDecompiledFunction() == null) {
                    nFail++;
                    String msg = res == null ? "null result" : sanitizeMsg(res.getErrorMessage());
                    resOut.write("0x" + hex + "\t" + f.getName() + "\tfailed\t" + bodySize + "\t0\t\t" + msg + "\n");
                    continue;
                }

                String cCode = res.getDecompiledFunction().getC();
                int nrCount = countOccurrences(cCode, "WARNING: Subroutine does not return");
                boolean bad = cCode.contains("halt_baddata")
                        || cCode.contains("Control flow encountered bad instruction data");
                File destDir = bad ? warnDir : cleanDir;
                String bucket = bad ? "warning" : "clean";
                if (bad) {
                    nWarn++;
                } else {
                    nClean++;
                }
                File outFile = new File(destDir, fname);
                try (Writer cw = new OutputStreamWriter(new FileOutputStream(outFile), "UTF-8")) {
                    cw.write("// " + f.getEntryPoint() + " " + f.getName() + " size=" + bodySize + "\n");
                    cw.write(cCode);
                }
                resOut.write("0x" + hex + "\t" + f.getName() + "\t" + bucket + "\t"
                        + bodySize + "\t" + nrCount + "\t" + bucket + "/" + fname + "\tok\n");
            }
        }
        ifc.dispose();
        println(String.format("FixFalseNoReturn summary: clean=%d warning=%d failed=%d", nClean, nWarn, nFail));
    }

    private static int countOccurrences(String text, String needle) {
        int count = 0;
        int idx = 0;
        while ((idx = text.indexOf(needle, idx)) >= 0) {
            count++;
            idx += needle.length();
        }
        return count;
    }

    private static String sanitizeMsg(String s) {
        if (s == null) return "";
        return s.replace('\t', ' ').replace('\n', ' ').replace('\r', ' ');
    }
}
