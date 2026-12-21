//! Which app this build is, set at build time (`build.rs`): the release app, or a dev profile
//! that runs beside an installed Hyperbox with its own app ID, folders, settings and keyring
//! items. A debug build is the `Devel` profile, unless `HYPERBOX_PROFILE` (in the environment or
//! the project's `.env`) names another one; `HYPERBOX_PROFILE=release` makes it the release app.

use std::path::{Path, PathBuf};

/// The profile's name: empty for the release app.
pub const NAME: &str = env!("HYPERBOX_PROFILE_NAME");

/// This build is the release app.
pub const RELEASE: bool = NAME.is_empty();

/// The app ID: the desktop entry, the D-Bus name and the Wayland app ID.
/// `email.hyperbox.Hyperbox`, or `email.hyperbox.Hyperbox.<profile>`.
pub const APP_ID: &str = env!("HYPERBOX_APP_ID");

/// The D-Bus object path of [`APP_ID`].
pub const APP_PATH: &str = env!("HYPERBOX_APP_PATH");

/// The app's folder name in the data, config and cache homes, and Qt's organization and
/// application name: `Hyperbox`, or `Hyperbox-<profile>`.
pub const FOLDER: &str = env!("HYPERBOX_FOLDER");

/// The lowercase name: the keyring items' `application` and the runtime folders.
/// `hyperbox`, or `hyperbox-<profile>`.
pub const SLUG: &str = env!("HYPERBOX_SLUG");

/// The app's URI scheme (`hyperbox:`, or `hyperbox-<profile>:`), registered by its desktop entry
/// as `x-scheme-handler`. A link to it brings the running app to the front (the browser pages
/// of a sign-in); the app reads nothing from it.
pub const URL_SCHEME: &str = env!("HYPERBOX_URL_SCHEME");

/// The one folder of every file the profile keeps (settings, mail, caches, the OAuth client
/// files), the same on every platform: `.hyperbox` (`.hyperbox-<profile>`) in the user's home
/// folder. `$HYPERBOX_HOME`, an absolute path, names another folder (tests, a copy of a profile).
///
/// Fork change (portable data): a package carrying Velopack's `.portable` marker keeps the
/// profile in a `data` folder beside the marker instead, so the whole package folder can move
/// between PCs. `$HYPERBOX_HOME` still wins over the marker.
pub fn home() -> PathBuf {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf));
    home_in(
        std::env::var_os("HYPERBOX_HOME").map(PathBuf::from),
        exe_dir.and_then(|dir| portable_data_in(&dir, |marker| marker.is_file())),
        std::env::home_dir(),
    )
}

/// The `data` folder of a portable package, from the folder the real binary runs in: the marker
/// beside the binary means `data` beside it too; a binary in the package's `current` folder
/// (the Windows portable zip, whose root holds the stub, `Update.exe` and the marker) means
/// `data` in the package root, outside `current`, which a Velopack update replaces whole.
fn portable_data_in(exe_dir: &Path, marker: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    if marker(&exe_dir.join(".portable")) {
        return Some(exe_dir.join("data"));
    }
    if exe_dir.file_name().is_some_and(|name| name == "current") {
        if let Some(root) = exe_dir.parent() {
            if marker(&root.join(".portable")) {
                return Some(root.join("data"));
            }
        }
    }
    None
}

fn home_in(
    chosen: Option<PathBuf>,
    portable: Option<PathBuf>,
    user_home: Option<PathBuf>,
) -> PathBuf {
    chosen
        .filter(|d| d.is_absolute())
        .or(portable)
        .unwrap_or_else(|| {
            user_home
                .filter(|h| h.is_absolute())
                .unwrap_or_else(std::env::temp_dir)
                .join(format!(".{SLUG}"))
        })
}

/// The settings file, in [`home`]: an INI file on every platform.
pub fn settings_file() -> PathBuf {
    home().join("settings.conf")
}

/// The log files and crash reports, in [`home`].
pub fn logs() -> PathBuf {
    home().join("logs")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_follows_the_profile() {
        if RELEASE {
            assert_eq!(APP_ID, "email.hyperbox.Hyperbox");
            assert_eq!((FOLDER, SLUG), ("Hyperbox", "hyperbox"));
        } else {
            assert_eq!(APP_ID, format!("email.hyperbox.Hyperbox.{NAME}"));
            assert_eq!(FOLDER, format!("Hyperbox-{NAME}"));
            assert_eq!(SLUG, format!("hyperbox-{}", NAME.to_lowercase()));
        }
        assert_eq!(APP_PATH, format!("/{}", APP_ID.replace('.', "/")));
    }

    #[test]
    fn the_home_folder_is_a_dot_folder_unless_one_is_chosen() {
        let dot = PathBuf::from(format!("/home/me/.{SLUG}"));
        assert_eq!(home_in(None, None, Some("/home/me".into())), dot);
        // A relative or empty choice is ignored, like a relative XDG folder.
        for chosen in ["", "copy"] {
            assert_eq!(
                home_in(Some(chosen.into()), None, Some("/home/me".into())),
                dot
            );
        }
        assert_eq!(
            home_in(Some("/tmp/copy".into()), None, Some("/home/me".into())),
            PathBuf::from("/tmp/copy")
        );
        assert!(home_in(None, None, None).starts_with(std::env::temp_dir()));
    }

    #[test]
    fn a_portable_package_keeps_its_data_in_the_package() {
        let marked = |marker: &Path| marker == Path::new("/pkg/.portable");
        // The Windows portable zip: the binary in `current`, the marker in the root.
        assert_eq!(
            portable_data_in(Path::new("/pkg/current"), marked),
            Some(PathBuf::from("/pkg/data"))
        );
        // A flat package: the binary and the marker in one folder.
        assert_eq!(
            portable_data_in(Path::new("/pkg"), marked),
            Some(PathBuf::from("/pkg/data"))
        );
        // No marker, no portable data: an installed build stays in the home folder, and a
        // marker further up than the package root is not this package's.
        assert_eq!(portable_data_in(Path::new("/opt/hyperbox"), marked), None);
        assert_eq!(
            portable_data_in(Path::new("/pkg/current/nested"), marked),
            None
        );
        // `$HYPERBOX_HOME` still wins over the marker.
        assert_eq!(
            home_in(
                Some("/tmp/copy".into()),
                Some("/pkg/data".into()),
                Some("/home/me".into())
            ),
            PathBuf::from("/tmp/copy")
        );
        assert_eq!(
            home_in(None, Some("/pkg/data".into()), Some("/home/me".into())),
            PathBuf::from("/pkg/data")
        );
    }
}
