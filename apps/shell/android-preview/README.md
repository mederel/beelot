# Preview test key

`preview-test-key.jks` signs the Android preview APK (`fr.beelot.app.preview`) in CI, so one preview install can replace another. It is a TEST KEY, made only for the preview app. It is not a Play key, not the upload key, and the server does not trust its certificate: BEELOT_ANDROID_CERT_SHA256 lists only the Play signing keys.

The password and alias are the standard debug ones (android / androiddebugkey), so Gradle's debug signing and the workflow's signing use the same key. Do not use it for any store build.
