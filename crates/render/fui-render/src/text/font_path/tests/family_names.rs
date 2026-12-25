// 合成字体的家族名解析。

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
