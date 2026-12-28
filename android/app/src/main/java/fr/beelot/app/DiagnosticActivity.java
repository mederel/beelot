package fr.beelot.app;

import android.app.Activity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.graphics.Typeface;
import android.os.Bundle;
import android.view.Gravity;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

import android.app.ActivityManager;
import android.app.ApplicationExitInfo;
import android.os.Build;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.Date;
import java.util.List;

/** Shows the last crash recorded by DiagnosticApplication, in its own process (see the diagnostic build). */
public class DiagnosticActivity extends Activity {
    /** The recent exits of this app's processes: the reason, the description and, when the system has one, the trace. */
    private String exitHistory() {
        if (Build.VERSION.SDK_INT < 30) {
            return "This Android version does not keep the exit history.";
        }
        ActivityManager manager = (ActivityManager) getSystemService(Context.ACTIVITY_SERVICE);
        List<ApplicationExitInfo> exits = manager.getHistoricalProcessExitReasons(getPackageName(), 0, 20);
        if (exits.isEmpty()) {
            return "No exits recorded for this app.";
        }
        StringBuilder out = new StringBuilder();
        for (ApplicationExitInfo info : exits) {
            out.append(new Date(info.getTimestamp())).append('\n')
                    .append("process: ").append(info.getProcessName()).append(", pid ").append(info.getPid()).append('\n')
                    .append("reason: ").append(info.getReason()).append(" (").append(reasonName(info.getReason())).append(")\n")
                    .append("status: ").append(info.getStatus()).append('\n')
                    .append("importance: ").append(info.getImportance()).append('\n')
                    .append("description: ").append(info.getDescription()).append('\n');
            try (InputStream trace = info.getTraceInputStream()) {
                if (trace != null) {
                    out.append("trace:\n").append(readUpTo(trace, 65536)).append('\n');
                }
            } catch (IOException e) {
                out.append("trace could not be read: ").append(e).append('\n');
            }
            out.append('\n');
        }
        return out.toString();
    }

    private static String readUpTo(InputStream in, int limit) throws IOException {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        byte[] buffer = new byte[4096];
        int total = 0;
        int read;
        while (total < limit && (read = in.read(buffer, 0, Math.min(buffer.length, limit - total))) != -1) {
            bytes.write(buffer, 0, read);
            total += read;
        }
        return bytes.toString(StandardCharsets.UTF_8);
    }

    /** The reasons by name. Reason 17 (memory limiter) is newer than the SDK this builds against, so it is numbered. */
    private static String reasonName(int reason) {
        switch (reason) {
            case ApplicationExitInfo.REASON_EXIT_SELF: return "exit by the app itself";
            case ApplicationExitInfo.REASON_SIGNALED: return "killed by a signal";
            case ApplicationExitInfo.REASON_LOW_MEMORY: return "low memory kill";
            case ApplicationExitInfo.REASON_CRASH: return "Java crash";
            case ApplicationExitInfo.REASON_CRASH_NATIVE: return "native crash";
            case ApplicationExitInfo.REASON_ANR: return "not responding (ANR)";
            case ApplicationExitInfo.REASON_INITIALIZATION_FAILURE: return "initialization failure";
            case ApplicationExitInfo.REASON_PERMISSION_CHANGE: return "permission change";
            case ApplicationExitInfo.REASON_EXCESSIVE_RESOURCE_USAGE: return "excessive resource use";
            case ApplicationExitInfo.REASON_USER_REQUESTED: return "stopped by the user";
            case ApplicationExitInfo.REASON_USER_STOPPED: return "force-stopped by the user";
            case ApplicationExitInfo.REASON_DEPENDENCY_DIED: return "dependency died";
            case ApplicationExitInfo.REASON_OTHER: return "other";
            case 17: return "memory limiter";
            default: return "unknown";
        }
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        String text;
        File file = new File(getFilesDir(), "last-crash.txt");
        try {
            text = file.exists() ? new String(Files.readAllBytes(file.toPath()), StandardCharsets.UTF_8)
                    : "No crash recorded yet. Start Beelot again, then open this screen.";
        } catch (IOException e) {
            text = "Could not read the crash file: " + e;
        }
        text = text + "\n\n=== Last exits of this app (ApplicationExitInfo, Android 11 and later) ===\n" + exitHistory();
        final String shown = text;

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setPadding(24, 24, 24, 24);

        Button copy = new Button(this);
        copy.setText("Copy the crash");
        copy.setOnClickListener(view -> {
            ClipboardManager clipboard = (ClipboardManager) getSystemService(Context.CLIPBOARD_SERVICE);
            clipboard.setPrimaryClip(ClipData.newPlainText("Beelot crash", shown));
        });
        root.addView(copy, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        ScrollView scroll = new ScrollView(this);
        TextView view = new TextView(this);
        view.setText(shown);
        view.setTypeface(Typeface.MONOSPACE);
        view.setTextIsSelectable(true);
        view.setGravity(Gravity.START);
        scroll.addView(view);
        root.addView(scroll, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f));

        setContentView(root);
    }
}
