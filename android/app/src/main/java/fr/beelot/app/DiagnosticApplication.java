package fr.beelot.app;

import android.app.Application;
import android.content.Context;
import android.content.Intent;

import java.io.File;
import java.io.FileOutputStream;
import java.io.PrintWriter;
import java.io.StringWriter;
import java.nio.charset.StandardCharsets;

/**
 * Used only by the diagnostic build (-PbeeloDiagnostic=true): it records an uncaught exception to a file and opens
 * DiagnosticActivity, in its own process, to show it. It is set before the startup providers run, so a crash in them
 * is recorded too. The release build does not use this class.
 */
public class DiagnosticApplication extends Application {
    @Override
    protected void attachBaseContext(Context base) {
        super.attachBaseContext(base);
        final Thread.UncaughtExceptionHandler previous = Thread.getDefaultUncaughtExceptionHandler();
        Thread.setDefaultUncaughtExceptionHandler((thread, throwable) -> {
            try {
                StringWriter writer = new StringWriter();
                throwable.printStackTrace(new PrintWriter(writer));
                String text = "Thread: " + thread.getName() + "\n" + writer;
                File file = new File(getFilesDir(), "last-crash.txt");
                try (FileOutputStream out = new FileOutputStream(file)) {
                    out.write(text.getBytes(StandardCharsets.UTF_8));
                }
                Intent intent = new Intent(this, DiagnosticActivity.class);
                intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TASK);
                startActivity(intent);
            } catch (Throwable ignored) {
                // Nothing more can be done in a dying process; the platform's crash dialog still follows.
            }
            if (previous != null) {
                previous.uncaughtException(thread, throwable);
            }
        });
    }
}
