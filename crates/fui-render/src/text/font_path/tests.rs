//! Tests of font name resolution.

use super::*;

#[test]
fn path_spec_requires_an_existing_file() {
    let existing = std::env::current_exe().expect("the test process's own path always exists");
    assert_eq!(
        FontSpec::Path(existing.clone()).resolve(),
        Some(FontFile::first(existing))
    );

    assert_eq!(
        FontSpec::Path(PathBuf::from("/nope/nowhere.ttf")).resolve(),
        None
    );
}

#[test]
fn check_tells_a_missing_font_from_one_that_cannot_be_drawn() {
    use crate::text::font::tests::bare_font;

    let dir = std::env::temp_dir().join(format!("fui-font-check-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let hvgl = dir.join("hvgl.ttf");
    std::fs::write(&hvgl, bare_font(&[b"cmap", b"hmtx", b"hvgl"])).unwrap();
    let glyf = dir.join("glyf.ttf");
    std::fs::write(&glyf, bare_font(&[b"cmap", b"glyf"])).unwrap();

    assert_eq!(FontSpec::Path(glyf).check(), Ok(()));
    assert_eq!(FontSpec::Path(hvgl).check(), Err(FontError::Unsupported));
    assert_eq!(
        FontSpec::Path(dir.join("missing.ttf")).check(),
        Err(FontError::NotFound)
    );
    assert_eq!(
        FontSpec::Name("fui 不存在的字体 42".into()).check(),
        Err(FontError::NotFound)
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(target_os = "macos")]
#[test]
fn coretext_finds_the_system_monospace_font() {
    let found = FontSpec::Name("Menlo".into()).resolve().expect("Menlo ships with macOS");
    assert!(found.path.to_string_lossy().contains("Menlo"));
    // A family name gives the regular face; a PostScript name picks the face in a collection.
    assert_eq!(found.postscript.as_deref(), Some("Menlo-Regular"));
    let bold = FontSpec::Name("Menlo-Bold".into()).resolve().unwrap();
    assert_eq!(bold.postscript.as_deref(), Some("Menlo-Bold"));
}

#[cfg(target_os = "macos")]
#[test]
fn coretext_does_not_report_a_substitute_as_a_hit() {
    // Unknown names, name prefixes and reserved `.` names are not found.
    for name in ["Fui 绝不会装的字体", "H", "Helvet", ".SF NS Mono", ""] {
        assert_eq!(FontSpec::Name(name.into()).resolve(), None, "{name:?}");
    }
}

#[cfg(target_os = "macos")]
#[test]
fn coretext_accepts_localized_family_names() {
    let found = FontSpec::Name("苹方-简".into()).resolve().expect("PingFang ships with macOS");
    assert_eq!(found.postscript.as_deref(), Some("PingFangSC-Regular"));
}

#[cfg(target_os = "macos")]
#[test]
fn font_files_with_spaces_in_their_names_are_found() {
    let found = FontSpec::Name("Hiragino Sans GB".into()).resolve();
    let found = found.expect("Hiragino Sans GB ships with macOS");
    assert!(
        found.path.ends_with("Hiragino Sans GB.ttc"),
        "{:?}",
        found.path
    );
}

#[cfg(target_os = "macos")]
#[test]
fn system_font_names_map_to_the_system_font_files() {
    let mono = FontSpec::Name("SF Mono".into()).resolve().unwrap();
    assert!(mono.path.ends_with("SFNSMono.ttf"));
    let ui = FontSpec::Name("sf pro".into()).resolve().unwrap();
    assert!(ui.path.ends_with("SFNS.ttf"));
}

/// Linux queries against an isolated fontconfig configuration, whatever fonts are installed.
#[cfg(target_os = "linux")]
mod fontconfig {
    use super::*;
    use crate::text::fontconfig::test_fonts::{self, Isolated};

    #[test]
    fn a_font_in_a_custom_directory_resolves() {
        let Some(isolated) = Isolated::new() else {
            return;
        };
        let spec = FontSpec::Name(test_fonts::DEFAULT.into());
        let found = spec.resolve().expect("fontconfig knows the test font");
        assert_eq!(found.path, isolated.regular(test_fonts::DEFAULT));
        assert_eq!(spec.check(), Ok(()));
    }

    #[test]
    fn a_missing_name_is_not_replaced_by_a_substitute() {
        let Some(_isolated) = Isolated::new() else {
            return;
        };
        let spec = FontSpec::Name("Fui Missing 7f3a".into());
        assert_eq!(spec.resolve(), None);
        assert_eq!(spec.check(), Err(FontError::NotFound));
        // Each name of a fallback list is judged on its own.
        assert!(resolve_face("Fui Missing 7f3a", true, true).is_none());
    }

    #[test]
    fn a_configured_alias_resolves_to_its_target() {
        let Some(isolated) = Isolated::new() else {
            return;
        };
        // The alias target is also the fallback for unknown names; it must still be found.
        assert_eq!(
            isolated.regular(isolated.alias()).as_path(),
            isolated.fallback()
        );
        let found = FontSpec::Name(test_fonts::ALIAS.into())
            .resolve()
            .expect("the configuration points the alias at a test family");
        assert_eq!(found.path, isolated.fallback());
    }

    #[test]
    fn a_family_name_with_pattern_syntax_is_taken_literally() {
        let Some(isolated) = Isolated::new() else {
            return;
        };
        for family in [test_fonts::LITERAL, test_fonts::OPTION] {
            let found =
                FontSpec::Name(family.into()).resolve().unwrap_or_else(|| panic!("{family:?}"));
            assert_eq!(found.path, isolated.regular(family), "{family:?}");
        }
    }

    #[test]
    fn a_request_for_italic_does_not_invent_an_italic_face() {
        let Some(isolated) = Isolated::new() else {
            return;
        };
        let found = resolve_face(test_fonts::TARGET, false, true).expect("the family exists");
        assert_eq!(found.file.path, isolated.regular(test_fonts::TARGET));
        assert!(
            !found.italic,
            "the family has no italic; the upright face is taken"
        );
        assert!(!found.bold);
    }

    #[test]
    fn a_real_italic_face_is_reported_as_italic() {
        let Some(isolated) = Isolated::new() else {
            return;
        };
        let found = resolve_face(test_fonts::ITALIC, false, true).expect("the family exists");
        assert_eq!(found.file.path, isolated.italic(test_fonts::ITALIC));
        assert!(found.italic);
        assert!(!found.bold);

        let found = resolve_face(test_fonts::ITALIC, false, false).expect("the family exists");
        assert_eq!(found.file.path, isolated.regular(test_fonts::ITALIC));
        assert!(!found.italic);
    }

    #[test]
    fn the_style_flags_describe_the_face_that_was_found() {
        let Some(isolated) = Isolated::new() else {
            return;
        };
        let found = resolve_face(test_fonts::TARGET, true, false).expect("the family exists");
        assert_eq!(found.file.path, isolated.bold(test_fonts::TARGET));
        assert!(found.bold);
        assert!(!found.italic);

        // Without an italic, bold is taken and the caller slants it.
        let found = resolve_face(test_fonts::TARGET, true, true).expect("the family exists");
        assert!(found.bold);
        assert!(!found.italic);
    }
}

#[test]
fn bytes_spec_is_a_font_without_a_file() {
    use crate::text::font::tests::bare_font;

    let glyf: &'static [u8] = bare_font(&[b"cmap", b"glyf"]).leak();
    let spec = FontSpec::Bytes(glyf);
    assert_eq!(spec.check(), Ok(()));
    assert_eq!(spec.resolve(), spec.resolve());
    assert_eq!(format!("{spec:?}"), format!("Bytes({} bytes)", glyf.len()));

    let hvgl: &'static [u8] = bare_font(&[b"cmap", b"hmtx", b"hvgl"]).leak();
    assert_eq!(FontSpec::Bytes(hvgl).check(), Err(FontError::Unsupported));
}

/// Fonts written to a fresh directory, and the index of their names as the font directories give.
struct Written {
    dir: PathBuf,
    index: Vec<(String, PathBuf)>,
}

impl Written {
    fn new(tag: &str, files: &[(&str, Vec<u8>)]) -> Written {
        let dir = std::env::temp_dir().join(format!("fui-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut index: Vec<(String, PathBuf)> = files
            .iter()
            .map(|(file, data)| {
                let path = dir.join(file);
                std::fs::write(&path, data).unwrap();
                let stem = file.rsplit_once('.').map_or(*file, |(stem, _)| stem);
                (normalize(stem), path)
            })
            .collect();
        index.sort_by(|a, b| a.1.cmp(&b.1));
        Written { dir, index }
    }

    fn path(&self, file: &str) -> PathBuf {
        self.dir.join(file)
    }
}

impl Drop for Written {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// A face of `family` named `style`, whose legacy family is `legacy` when given.
fn face(family: &str, style: &str, legacy: Option<&str>, weight: u16, italic: bool) -> Vec<u8> {
    use crate::text::test_font::{Names, named};
    let names = match legacy {
        Some(legacy) => Names {
            family: legacy,
            subfamily: if italic { "Italic" } else { "Regular" },
            typographic_family: Some(family),
            typographic_subfamily: Some(style),
        },
        None => Names {
            family,
            subfamily: style,
            typographic_family: Some(family),
            typographic_subfamily: Some(style),
        },
    };
    named(&names, weight, italic)
}

/// A family split into one file per weight, with an unusual Regular at 330 and Medium at 380,
/// whose Medium and Light are each the "Regular" of a legacy family of their own.
fn split_family() -> Written {
    const FAMILY: &str = "Fui Split";
    Written::new(
        "split",
        &[
            ("FuiSplit-Bold.ttf", face(FAMILY, "Bold", None, 700, false)),
            (
                "FuiSplit-BoldItalic.ttf",
                face(FAMILY, "Bold Italic", None, 700, true),
            ),
            (
                "FuiSplit-Italic.ttf",
                face(FAMILY, "Italic", None, 330, true),
            ),
            (
                "FuiSplit-Light.ttf",
                face(FAMILY, "Light", Some("Fui Split Light"), 300, false),
            ),
            (
                "FuiSplit-Medium.ttf",
                face(FAMILY, "Medium", Some("Fui Split Medium"), 380, false),
            ),
            (
                "FuiSplit-Regular.ttf",
                face(FAMILY, "Regular", None, 330, false),
            ),
        ],
    )
}

#[test]
fn a_family_split_by_weight_loads_its_regular_file() {
    let fonts = split_family();
    // `Bold` sorts first, and Medium is nearer 400 than Regular.
    assert!(fonts.index[0].1.ends_with("FuiSplit-Bold.ttf"));
    let found = by_file_name(&fonts.index, "Fui Split").expect("the files match the name");
    // A file of one face is named by its path, as platform candidates are.
    assert_eq!(found, FontFile::first(fonts.path("FuiSplit-Regular.ttf")));
    // A styled name finds its own file, upright before italic.
    let bold = by_file_name(&fonts.index, "Fui Split Bold").unwrap();
    assert_eq!(bold.path, fonts.path("FuiSplit-Bold.ttf"));
}

#[test]
fn a_family_without_typographic_names_trusts_its_legacy_style() {
    use crate::text::test_font::{Names, named};
    let legacy = |subfamily, weight| {
        let names = Names {
            family: "Fui Legacy",
            subfamily,
            typographic_family: None,
            typographic_subfamily: None,
        };
        named(&names, weight, false)
    };
    let fonts = Written::new(
        "legacy",
        &[
            ("FuiLegacy-Bold.ttf", legacy("Bold", 700)),
            ("FuiLegacy-Book.ttf", legacy("Book", 420)),
            ("FuiLegacy-Regular.ttf", legacy("Regular", 300)),
        ],
    );
    let found = by_file_name(&fonts.index, "Fui Legacy").unwrap();
    assert_eq!(found.path, fonts.path("FuiLegacy-Regular.ttf"));
}

#[test]
fn the_named_family_comes_before_longer_names_sharing_its_start() {
    let fonts = Written::new(
        "longer",
        &[
            (
                "FuiSeg-Alpha.ttf",
                face("Fui Seg Alpha", "Regular", None, 400, false),
            ),
            (
                "FuiSeg-Text.ttf",
                face("Fui Seg", "Regular", None, 400, false),
            ),
        ],
    );
    let found = by_file_name(&fonts.index, "Fui Seg").unwrap();
    assert_eq!(found.path, fonts.path("FuiSeg-Text.ttf"));
}

#[test]
fn a_collection_gives_its_regular_face() {
    use crate::text::test_font::collection;
    let fonts = Written::new(
        "collection-order",
        &[(
            "FuiPack.ttc",
            collection(&[
                ("Fui Pack", "Bold", 700, false),
                ("Fui Pack", "Regular", 400, false),
            ]),
        )],
    );
    let found = by_file_name(&fonts.index, "Fui Pack").unwrap();
    assert_eq!(
        (found.index, found.postscript.as_deref()),
        (Some(1), Some("FuiPack-Regular"))
    );
}

#[test]
fn a_legacy_style_does_not_count_outside_the_whole_family() {
    use crate::text::test_font::{Names, named};
    // Typographic family without a typographic style: each legacy "Regular" is the regular face
    // of a smaller family only.
    let face = |legacy, weight| {
        let names = Names {
            family: legacy,
            subfamily: "Regular",
            typographic_family: Some("Fui Part"),
            typographic_subfamily: None,
        };
        named(&names, weight, false)
    };
    let fonts = Written::new(
        "part",
        &[
            // Nearer 400 than the regular face.
            ("FuiPart-Medium.ttf", face("Fui Part Medium", 380)),
            ("FuiPart-Plain.ttf", face("Fui Part", 330)),
        ],
    );
    let found = by_file_name(&fonts.index, "Fui Part").unwrap();
    assert_eq!(found.path, fonts.path("FuiPart-Plain.ttf"));
}

#[test]
fn names_that_match_no_drawable_face_report_the_first_file() {
    let fonts = Written::new(
        "undrawable",
        &[
            ("FuiBitmap.fon", vec![0; 16]),
            ("FuiBitmap-Note.txt", b"not a font".to_vec()),
        ],
    );
    assert_eq!(
        by_file_name(&fonts.index, ""),
        None,
        "a blank name matches nothing"
    );
    let found = by_file_name(&fonts.index, "Fui Bitmap").unwrap();
    assert_eq!(found, FontFile::first(fonts.index[0].1.clone()));
}
