# BrowserLauncherActivity overrides the launcher's protected hooks. R8 renames unlisted members, which would turn the overrides
# into dead code in the release build, so the names of these hooks are kept.
-keepclassmembers class com.google.androidbrowserhelper.trusted.LauncherActivity {
    protected *** createTwaLauncher();
    protected *** getMetadata();
    protected *** getFallbackStrategy();
}
