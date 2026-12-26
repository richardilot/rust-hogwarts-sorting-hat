//! One complete version of the app per language, and how an address chooses it (CR-006).
//!
//! The language is part of the path, because the app has no cookies: `/start` is English,
//! `/nl/start` is Dutch. Result codes are the same in every language.

use std::convert::Infallible;

use axum::{extract::FromRequestParts, http::request::Parts};

use super::ui::Ui;
use crate::domain::{DataError, Domain, Lang};

/// Everything a page needs in one language.
pub struct Edition {
    pub lang: Lang,
    pub domain: Domain,
    pub ui: Ui,
}

impl Edition {
    fn load(lang: Lang) -> Result<Self, DataError> {
        Ok(Self {
            lang,
            domain: Domain::load_in(lang)?,
            ui: Ui::load(lang)?,
        })
    }

    /// The same page in another language, for the switcher.
    pub fn path_in(&self, lang: &Lang, path: &str) -> String {
        localised(*lang, path)
    }

    /// `/start` → `/nl/start`
    pub fn path(&self, path: &str) -> String {
        localised(self.lang, path)
    }
}

/// The start of every address in this language. English keeps the addresses from before CR-006.
pub const fn prefix(lang: Lang) -> &'static str {
    match lang {
        Lang::English => "",
        Lang::Indonesian => "/id",
        Lang::Dutch => "/nl",
    }
}

/// The address of a page in a language. The landing page is `/`, `/id` or `/nl`.
pub fn localised(lang: Lang, path: &str) -> String {
    match (prefix(lang), path) {
        ("", path) => path.to_owned(),
        (prefix, "/") => prefix.to_owned(),
        (prefix, path) => format!("{prefix}{path}"),
    }
}

/// All languages, in `Lang` order. Loaded once at startup.
pub struct Editions([Edition; Lang::ALL.len()]);

impl Editions {
    pub fn load() -> Result<Self, DataError> {
        let [english, indonesian, dutch] = Lang::ALL.map(Edition::load);
        Ok(Self([english?, indonesian?, dutch?]))
    }

    pub const fn get(&self, lang: Lang) -> &Edition {
        &self.0[lang.index()]
    }

    /// Also works for addresses that do not exist, so an error page keeps the language.
    pub fn for_path(&self, path: &str) -> &Edition {
        let first = path.split('/').nth(1).unwrap_or_default();
        let found = self
            .0
            .iter()
            .find(|edition| prefix(edition.lang).strip_prefix('/') == Some(first));
        found.unwrap_or(self.get(Lang::English))
    }
}

impl FromRequestParts<&'static Editions> for &'static Edition {
    type Rejection = Infallible;

    async fn from_request_parts(
        parts: &mut Parts,
        editions: &&'static Editions,
    ) -> Result<Self, Infallible> {
        Ok(editions.for_path(parts.uri.path()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_part_of_the_path_chooses_the_language() {
        let editions = Editions::load().unwrap();
        for (path, lang) in [
            ("/", Lang::English),
            ("/start", Lang::English),
            ("/nl", Lang::Dutch),
            ("/nl/", Lang::Dutch),
            ("/nl/r/code", Lang::Dutch),
            ("/id/no-such-page", Lang::Indonesian),
            ("/idea", Lang::English),
            ("/r/nl", Lang::English),
            ("", Lang::English),
        ] {
            assert_eq!(editions.for_path(path).lang, lang, "{path}");
        }
    }

    #[test]
    fn addresses_are_built_and_read_the_same_way() {
        let editions = Editions::load().unwrap();
        for lang in Lang::ALL {
            for path in ["/", "/about", "/r/code"] {
                assert_eq!(editions.for_path(&localised(lang, path)).lang, lang);
            }
        }
        assert_eq!(localised(Lang::Dutch, "/"), "/nl");
        assert_eq!(localised(Lang::Dutch, "/start"), "/nl/start");
        assert_eq!(localised(Lang::English, "/"), "/");
    }
}
