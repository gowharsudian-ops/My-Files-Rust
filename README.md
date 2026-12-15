# My Files Rust

An Android file manager prototype inspired by the Samsung My Files tablet layout.

## Current local features

- Browse internal shared storage and navigate into folders.
- Filter Images, Videos, Audio, Documents, Downloads, and APK installation files by file extension.
- Search the current listing by filename.
- Select an item and rename or delete it.
- Copy or cut an item, then paste it into the current folder.
- Create new folders.
- Show file sizes and basic folder/file rows.

## Android storage access

The app declares `MANAGE_EXTERNAL_STORAGE`, but Android still requires the user to grant **All files access** in system Settings. The app does not yet launch that permission screen automatically. If access is not granted, storage listings may appear empty or unavailable.

## Not implemented yet

This is not a complete Samsung My Files replacement. Multi-select, opening files with Android apps, sharing, sorting controls, view modes, archive/compress and extract, recycle bin, storage analysis, SD-card browsing, cloud sign-in/sync (OneDrive and Google Drive), thumbnails, and Android-native permission flows still need implementation. Cloud entries are visual placeholders.

## Build and signing

Push to `main` or manually run the GitHub Actions workflow. A signed APK requires the four `ANDROID_*` repository Actions secrets described in the workflow setup. Keep the same release keystore backed up securely for future app updates.
