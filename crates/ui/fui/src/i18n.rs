//! Translations of the application's own text, written in Fluent files (`.ftl`).
//!
//! Add one file per language to [`Translations`] and [install](Translations::install) them
//! when the app starts. [`t!`](crate::t) then looks text up by message id in the current
//! language. [`Ui::set_language`](crate::Ui::set_language) changes the language, together with
//! the framework's own text.
//!
//! The translations are shared by the whole process.
//!
//! # Examples
//!
//! ```
//! use fui::i18n::Translations;
//! use fui::t;
//!
//! Translations::new()
//!     .add("en-US", "save = Save\nfiles = { $count -> \n [one] One file\n *[other] { $count } files\n}")
//!     .add("zh-CN", "save = 保存\nfiles = { $count } 个文件")
//!     .install();
//! fui::i18n::set_language("en-US");
//! assert_eq!(t!("save").to_string(), "Save");
//! assert_eq!(t!("files", count = 1).to_string(), "One file");
//! fui::i18n::set_language("zh-CN");
//! assert_eq!(t!("files", count = 3).to_string(), "3 个文件");
//! ```

mod catalog;
mod message;

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fmt;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{PoisonError, RwLock};

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use fluent_langneg::{NegotiationStrategy, negotiate_languages};
use fluent_syntax::ast;
use unic_langid::LanguageIdentifier;

use crate::Locale;

use catalog::choose;
pub(crate) use catalog::{current_locale, locale_since};
pub use catalog::{language, languages, set_language};
pub use message::{Arg, Message};

/// The installed translations, `None` until [`Translations::install`].
static CATALOG: RwLock<Option<Catalog>> = RwLock::new(None);
/// Index of the current language in the catalog.
static CURRENT: AtomicUsize = AtomicUsize::new(0);
/// Changes with every installation and change of language, for windows to follow.
static REVISION: AtomicU64 = AtomicU64::new(0);

struct Catalog {
    /// The source language first.
    languages: Vec<Language>,
}

struct Language {
    tag: String,
    bundle: FluentBundle<FluentResource>,
    /// The framework's text for this language, when not a built-in one.
    locale: Option<Locale>,
}

/// The application's translations: one or more Fluent files per language.
///
/// The first language added is the source language. A message missing from another language
/// is taken from it; a message missing from both shows its id.
///
/// # Examples
///
/// ```
/// use fui::i18n::Translations;
///
/// fn translations() -> Translations {
///     Translations::new()
///         .add("en-US", "save = Save")
///         .add("zh-CN", "save = 保存")
/// }
///
/// // In `main`:
/// translations().install();
///
/// // In a test, so that a missing or broken translation fails the build:
/// assert_eq!(translations().check(), Vec::<String>::new());
/// ```
#[derive(Default)]
pub struct Translations {
    sources: Vec<Source>,
}

struct Source {
    tag: String,
    files: Vec<Cow<'static, str>>,
    locale: Option<Locale>,
}

impl Translations {
    /// No translations yet.
    pub fn new() -> Translations {
        Translations::default()
    }

    /// Adds a Fluent file for the language `tag`, such as `"en-US"` or `"zh-CN"`. A language
    /// may have several files; their messages are combined. Embed the files in the program
    /// with `include_str!`.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::i18n::Translations;
    ///
    /// let translations = Translations::new()
    ///     .add("en-US", "save = Save")
    ///     .add("en-US", "open = Open")
    ///     .add("zh-CN", "save = 保存\nopen = 打开");
    /// assert!(translations.check().is_empty());
    /// ```
    pub fn add(mut self, tag: &str, file: impl Into<Cow<'static, str>>) -> Translations {
        let file = file.into();
        match self.sources.iter_mut().find(|s| s.tag.eq_ignore_ascii_case(tag)) {
            Some(source) => source.files.push(file),
            None => self.sources.push(Source {
                tag: tag.to_owned(),
                files: vec![file],
                locale: None,
            }),
        }
        self
    }

    /// Sets the framework's own text for the language `tag`, for a language without a
    /// built-in [`Locale`]. Built-in languages need nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Locale;
    /// use fui::i18n::Translations;
    ///
    /// let mut german = Locale::en();
    /// german.cancel = "Abbrechen";
    /// let translations = Translations::new()
    ///     .add("en-US", "save = Save")
    ///     .add("de-DE", "save = Speichern")
    ///     .locale("de-DE", german);
    /// ```
    pub fn locale(mut self, tag: &str, locale: Locale) -> Translations {
        if let Some(source) = self.sources.iter_mut().find(|s| s.tag.eq_ignore_ascii_case(tag)) {
            source.locale = Some(locale);
        }
        self
    }

    /// Returns the problems in the translations, one line each, or nothing: files that do
    /// not parse, messages and attributes that a language lacks or that the source language
    /// lacks, and messages whose variables differ from the source language's.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::i18n::Translations;
    ///
    /// let problems = Translations::new()
    ///     .add("en-US", "save = Save\nopen = Open")
    ///     .add("zh-CN", "save = 保存")
    ///     .check();
    /// assert_eq!(problems, ["zh-CN: open is missing"]);
    /// ```
    pub fn check(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let mut messages = Vec::new();
        for source in &self.sources {
            let mut found = Messages::default();
            for file in &source.files {
                let resource = match FluentResource::try_new(file.to_string()) {
                    Ok(resource) => resource,
                    Err((resource, errors)) => {
                        for error in errors {
                            let line = file[..error.pos.start.min(file.len())].lines().count();
                            problems.push(format!(
                                "{}: line {}: {}",
                                source.tag,
                                line.max(1),
                                error
                            ));
                        }
                        resource
                    }
                };
                found.read(&resource);
            }
            messages.push(found);
        }
        let Some((first, others)) = messages.split_first() else {
            return problems;
        };
        let source = &self.sources[0].tag;
        for (language, found) in self.sources[1..].iter().zip(others) {
            let tag = &language.tag;
            for id in first.ids.difference(&found.ids) {
                problems.push(format!("{tag}: {id} is missing"));
            }
            for id in found.ids.difference(&first.ids) {
                problems.push(format!("{tag}: {id} is not in {source}"));
            }
            for (id, variables) in &found.variables {
                let expected = first.variables.iter().find(|(other, _)| other == id);
                if let Some((_, expected)) = expected
                    && expected != variables
                {
                    problems.push(format!(
                        "{tag}: {id} uses {}, {source} uses {}",
                        list(variables),
                        list(expected)
                    ));
                }
            }
        }
        problems
    }

    /// Makes these the translations of the whole process, replacing any installed before, and
    /// chooses the first of the user's [preferred languages](crate::preferred_languages) that
    /// they include, or the source language.
    ///
    /// Problems in the files do not stop the installation: what parses is used.
    /// [`check`](Translations::check) reports them.
    pub fn install(self) {
        let languages: Vec<Language> = self
            .sources
            .into_iter()
            .map(|source| {
                let id = source.tag.parse().unwrap_or_default();
                let mut bundle = FluentBundle::new_concurrent(vec![id]);
                // Isolation marks around arguments would end up in copied text.
                bundle.set_use_isolating(false);
                for file in source.files {
                    let resource = match FluentResource::try_new(file.into_owned()) {
                        Ok(resource) | Err((resource, _)) => resource,
                    };
                    bundle.add_resource_overriding(resource);
                }
                Language {
                    tag: source.tag,
                    bundle,
                    locale: source.locale,
                }
            })
            .collect();
        let preferred = choose(&languages, &crate::preferred_languages()).unwrap_or(0);
        *CATALOG.write().unwrap_or_else(PoisonError::into_inner) = Some(Catalog { languages });
        CURRENT.store(preferred, Ordering::Relaxed);
        REVISION.fetch_add(1, Ordering::Release);
    }
}

/// The messages of one language: ids with `message.attribute` for attributes, and the
/// variables each message uses.
#[derive(Default)]
struct Messages {
    ids: BTreeSet<String>,
    variables: Vec<(String, BTreeSet<String>)>,
}

impl Messages {
    fn read(&mut self, resource: &FluentResource) {
        for entry in resource.entries() {
            let ast::Entry::Message(message) = entry else {
                continue;
            };
            let name = message.id.name;
            let mut variables = BTreeSet::new();
            if let Some(value) = &message.value {
                self.ids.insert(name.to_owned());
                pattern_variables(value, &mut variables);
            }
            for attribute in &message.attributes {
                let id = format!("{name}.{}", attribute.id.name);
                let mut own = BTreeSet::new();
                pattern_variables(&attribute.value, &mut own);
                self.variables.push((id.clone(), own));
                self.ids.insert(id);
            }
            self.variables.push((name.to_owned(), variables));
        }
    }
}

fn pattern_variables(pattern: &ast::Pattern<&str>, out: &mut BTreeSet<String>) {
    for element in &pattern.elements {
        if let ast::PatternElement::Placeable { expression } = element {
            expression_variables(expression, out);
        }
    }
}

fn expression_variables(expression: &ast::Expression<&str>, out: &mut BTreeSet<String>) {
    match expression {
        ast::Expression::Inline(inline) => inline_variables(inline, out),
        ast::Expression::Select { selector, variants } => {
            inline_variables(selector, out);
            for variant in variants {
                pattern_variables(&variant.value, out);
            }
        }
    }
}

fn inline_variables(expression: &ast::InlineExpression<&str>, out: &mut BTreeSet<String>) {
    match expression {
        ast::InlineExpression::VariableReference { id } => {
            out.insert(id.name.to_owned());
        }
        ast::InlineExpression::FunctionReference { arguments, .. } => {
            for argument in &arguments.positional {
                inline_variables(argument, out);
            }
            for argument in &arguments.named {
                inline_variables(&argument.value, out);
            }
        }
        ast::InlineExpression::Placeable { expression } => expression_variables(expression, out),
        _ => {}
    }
}

fn list(variables: &BTreeSet<String>) -> String {
    if variables.is_empty() {
        return "no variables".to_owned();
    }
    let names: Vec<String> = variables.iter().map(|v| format!("${v}")).collect();
    names.join(", ")
}
