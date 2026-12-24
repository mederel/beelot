#!/usr/bin/env python3
# Uploads a signed Android App Bundle to one Google Play track through the Google Play Developer API (US-128):
#   play-upload.py BUNDLE.aab PACKAGE TRACK VERSION_NAME VERSION_CODE
# The credentials are the service account key in the environment variable PLAY_SERVICE_ACCOUNT_JSON, never on the
# command line. The release is set to "completed" on the track, so the testers of that track get it at once: choose an
# internal track first and promote to production by hand in Play Console.
import json
import os
import sys

import google.auth.transport.requests
from google.oauth2 import service_account
import requests

API = "https://androidpublisher.googleapis.com/androidpublisher/v3/applications"
UPLOAD = "https://androidpublisher.googleapis.com/upload/androidpublisher/v3/applications"
SCOPE = ["https://www.googleapis.com/auth/androidpublisher"]


def main() -> None:
    if len(sys.argv) != 6:
        sys.exit(__doc__)
    bundle, package, track, version_name, version_code = sys.argv[1:]
    key = os.environ.get("PLAY_SERVICE_ACCOUNT_JSON", "")
    if not key:
        sys.exit("PLAY_SERVICE_ACCOUNT_JSON is empty: nothing uploaded")

    credentials = service_account.Credentials.from_service_account_info(json.loads(key), scopes=SCOPE)
    session = requests.Session()
    session.headers["Authorization"] = "Bearer " + _token(credentials)

    def check(response: requests.Response) -> dict:
        if not response.ok:
            # The body names the cause (for example a version code already used); the key is never in it.
            sys.exit(f"Google Play API answered {response.status_code}: {response.text}")
        return response.json() if response.content else {}

    edit = check(session.post(f"{API}/{package}/edits", json={}))["id"]
    with open(bundle, "rb") as file:
        uploaded = check(session.post(
            f"{UPLOAD}/{package}/edits/{edit}/bundles",
            params={"uploadType": "media"},
            data=file,
            headers={"Content-Type": "application/octet-stream"},
        ))
    if str(uploaded["versionCode"]) != version_code:
        sys.exit(f"Play reads version code {uploaded['versionCode']}, expected {version_code}")
    check(session.put(f"{API}/{package}/edits/{edit}/tracks/{track}", json={
        "track": track,
        "releases": [{
            "name": version_name,
            "versionCodes": [version_code],
            "status": "completed",
        }],
    }))
    check(session.post(f"{API}/{package}/edits/{edit}:commit", json={}))
    print(f"Uploaded {version_name} (version code {version_code}) to the {track} track of {package}.")


def _token(credentials) -> str:
    credentials.refresh(google.auth.transport.requests.Request())
    return credentials.token


if __name__ == "__main__":
    main()
