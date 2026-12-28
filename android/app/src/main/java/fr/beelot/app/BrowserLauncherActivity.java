package fr.beelot.app;

import com.google.androidbrowserhelper.trusted.LauncherActivity;
import com.google.androidbrowserhelper.trusted.SessionStore;
import com.google.androidbrowserhelper.trusted.SharedPreferencesTokenStore;
import com.google.androidbrowserhelper.trusted.TwaLauncher;

/**
 * The launcher of Beelot. It opens the browser the player picked (see {@link BrowserChoice}); with no choice it opens
 * the library's own pick, Chrome when installed, otherwise the default browser.
 */
public class BrowserLauncherActivity extends LauncherActivity {
    @Override
    protected TwaLauncher createTwaLauncher() {
        String browser = BrowserChoice.picked(this);
        if (browser == null) {
            browser = BrowserChoice.automatic(this);
        }
        if (browser == null) {
            return super.createTwaLauncher();
        }
        return new TwaLauncher(this, browser, SessionStore.makeSessionId(getTaskId()),
                new SharedPreferencesTokenStore(this), getMetadata().launchingBrowserToken);
    }
}
