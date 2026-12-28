package fr.beelot.app;

import android.app.Activity;
import android.content.Intent;
import android.content.pm.ResolveInfo;
import android.net.Uri;
import android.os.Bundle;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.RadioButton;
import android.widget.RadioGroup;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;

import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/** Where the player picks the browser Beelot opens in. Opened from the long press on the app icon. */
public class BrowserChoiceActivity extends Activity {
    private static final int PADDING = 24;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        LinearLayout page = new LinearLayout(this);
        page.setOrientation(LinearLayout.VERTICAL);
        page.setPadding(PADDING, PADDING, PADDING, PADDING);

        TextView intro = new TextView(this);
        intro.setText(R.string.browser_choice_intro);
        page.addView(intro);

        RadioGroup group = new RadioGroup(this);
        String picked = BrowserChoice.picked(this);
        group.addView(option(getString(R.string.browser_choice_automatic), null, picked == null, null));
        for (Browser browser : browsers()) {
            boolean full = BrowserChoice.supportsTrustedWebActivities(this, browser.packageName);
            String note = getString(full ? R.string.browser_choice_full_screen : R.string.browser_choice_address_bar);
            group.addView(option(browser.label, note, browser.packageName.equals(picked), browser.packageName));
        }
        ScrollView scroll = new ScrollView(this);
        scroll.addView(group);
        page.addView(scroll, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, 0, 1f));

        Button save = new Button(this);
        save.setText(R.string.browser_choice_save);
        save.setOnClickListener(view -> {
            int id = group.getCheckedRadioButtonId();
            Object chosen = id == -1 ? null : findViewById(id).getTag();
            BrowserChoice.save(this, (String) chosen);
            Toast.makeText(this, R.string.browser_choice_saved, Toast.LENGTH_SHORT).show();
            finish();
        });
        page.addView(save);
        setContentView(page);
    }

    /** One choice per browser: the first activity each package offers for a web address. */
    private List<Browser> browsers() {
        Intent web = new Intent(Intent.ACTION_VIEW, Uri.parse("https://beelot.fr/"));
        web.addCategory(Intent.CATEGORY_BROWSABLE);
        List<ResolveInfo> found = getPackageManager().queryIntentActivities(web, 0);
        Set<String> seen = new HashSet<>();
        List<Browser> browsers = new ArrayList<>();
        for (ResolveInfo info : found) {
            String packageName = info.activityInfo.packageName;
            if (packageName.equals(getPackageName()) || !seen.add(packageName)) {
                continue;
            }
            browsers.add(new Browser(packageName, info.loadLabel(getPackageManager()).toString()));
        }
        return browsers;
    }

    private RadioButton option(String label, String note, boolean checked, String packageName) {
        RadioButton button = new RadioButton(this);
        button.setText(note == null ? label : label + "\n" + note);
        button.setChecked(checked);
        button.setTag(packageName);
        button.setId(View.generateViewId());
        return button;
    }

    private static final class Browser {
        final String packageName;
        final String label;

        Browser(String packageName, String label) {
            this.packageName = packageName;
            this.label = label;
        }
    }
}
