# My Files Rust

An early Rust-based Android file manager with a clean, One UI-inspired red header and a simple storage browser.

## Build

Push to `main` or run the **Build Android APK** workflow manually from the Actions tab. Download the APK from the workflow run's artifacts.

## Storage access

The app declares `MANAGE_EXTERNAL_STORAGE`. Android may still require the user to grant **All files access** in Settings. The first version does not yet open that Settings screen automatically.

## Current status

This is an initial prototype. It currently lists folders and files and lets you navigate into folders. File opening, copy/move/delete, search, thumbnails, and a polished launcher icon are not implemented yet.
