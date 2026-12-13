pluginManagement {
    repositories {
        google()
        // Google's mirror of Maven Central first: the runners of CI share an address that Maven Central answers with 429
        // (Too Many Requests); Maven Central stays as the fallback.
        maven("https://maven-central.storage-download.googleapis.com/maven2/")
        mavenCentral()
        gradlePluginPortal()
    }
}
dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        // Google's mirror of Maven Central first: the runners of CI share an address that Maven Central answers with 429
        // (Too Many Requests); Maven Central stays as the fallback.
        maven("https://maven-central.storage-download.googleapis.com/maven2/")
        mavenCentral()
    }
}
rootProject.name = "beelot-android"
include(":app")
