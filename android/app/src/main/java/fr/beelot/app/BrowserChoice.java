package fr.beelot.app;

import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;

import androidx.browser.customtabs.CustomTabsService;

/**
 * The browser the player picked for Beelot, kept on the phone. Automatic (no choice) means Chrome when it is installed,
 * otherwise the phone's default browser.
 */
final class BrowserChoice {
    static final String CHROME = "com.android.chrome";
    private static final String PREFERENCES = "browser_choice";
    private static final String KEY = "browser";

    private BrowserChoice() {}

    /** The picked browser, or null for automatic. A picked browser that is no longer installed counts as automatic. */
    static String picked(Context context) {
        String browser = prefs(context).getString(KEY, null);
        return browser != null && isInstalled(context, browser) ? browser : null;
    }

    /** Keeps the player's choice; null means automatic. */
    static void save(Context context, String browser) {
        prefs(context).edit().putString(KEY, browser).apply();
    }

    /** The browser used when nothing was picked: Chrome when installed, otherwise null (the library's default). */
    static String automatic(Context context) {
        return isInstalled(context, CHROME) ? CHROME : null;
    }

    static boolean isInstalled(Context context, String packageName) {
        try {
            context.getPackageManager().getPackageInfo(packageName, 0);
            return true;
        } catch (PackageManager.NameNotFoundException e) {
            return false;
        }
    }

    /** Whether the browser can open a Trusted Web Activity, which is what gives the full-screen view. */
    static boolean supportsTrustedWebActivities(Context context, String packageName) {
        Intent connection = new Intent(CustomTabsService.ACTION_CUSTOM_TABS_CONNECTION).setPackage(packageName);
        connection.addCategory(CustomTabsService.TRUSTED_WEB_ACTIVITY_CATEGORY);
        return !context.getPackageManager().queryIntentServices(connection, 0).isEmpty();
    }

    private static SharedPreferences prefs(Context context) {
        return context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE);
    }
}
