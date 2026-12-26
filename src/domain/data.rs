//! Loads `data/*.toml` and checks it thoroughly before anything uses it (03 §3).
//!
//! The `Raw*` structs mirror the files. `Domain` is the validated, precomputed form.

use std::{collections::HashMap, fmt};

use serde::Deserialize;

use super::{
    content::{Content, RawContent},
    lang::Lang,
    mode::Mode,
    model::{
        Choice, DARK_ITEMS, HOUSES, House, Item, Key, STANDARD_ITEMS, STANDARD_TRAITS, TRAITS,
        Trait,
    },
    stats,
    translation::Translation,
};

const ITEMS_TOML: &str = include_str!("../../data/items.toml");
const SCORING_TOML: &str = include_str!("../../data/scoring.toml");
const CONTENT_TOML: &str = include_str!("../../data/content.toml");

/// The translated items and written copy of a language. English is the original, so it has none.
const fn translated_files(lang: Lang) -> Option<[&'static str; 2]> {
    match lang {
        Lang::English => None,
        Lang::Indonesian => Some([
            include_str!("../../data/id/items.toml"),
            include_str!("../../data/id/content.toml"),
        ]),
        Lang::Dutch => Some([
            include_str!("../../data/nl/items.toml"),
            include_str!("../../data/nl/content.toml"),
        ]),
    }
}

const STANDARD_COUNTS: [usize; STANDARD_TRAITS] = [6, 6, 6, 6, 6, 5, 5];
const DARK_COUNTS: [usize; 3] = [9, 9, 9];

/// Why the data files were rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataError {
    Parse(String),
    Invalid(String),
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(message) => write!(f, "cannot read the data files: {message}"),
            Self::Invalid(message) => write!(f, "the data files are inconsistent: {message}"),
        }
    }
}

impl std::error::Error for DataError {}

pub(super) fn invalid<T>(message: impl Into<String>) -> Result<T, DataError> {
    Err(DataError::Invalid(message.into()))
}

/// Returns an error with this message unless the condition holds.
pub(super) fn ensure(condition: bool, message: impl Into<String>) -> Result<(), DataError> {
    if condition { Ok(()) } else { invalid(message) }
}

// ── The files as written ────────────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct RawItems {
    stem: String,
    instruction: String,
    scale: RawScale,
    sources: HashMap<String, RawSource>,
    items: Vec<RawItem>,
    hat_question: RawHatQuestion,
    dark: RawDark,
    dark_items: Vec<RawItem>,
}

#[derive(Deserialize)]
struct RawScale {
    labels: [String; 5],
}

#[derive(Deserialize)]
struct RawSource {
    label: String,
}

#[derive(Deserialize)]
struct RawItem {
    id: String,
    order: usize,
    #[serde(rename = "trait")]
    measures: String,
    key: String,
    text: String,
    source: String,
    facet: Option<String>,
    verified: bool,
}

#[derive(Deserialize)]
struct RawHatQuestion {
    title: String,
    prompt: String,
    note: String,
    options: Vec<RawOption>,
}

#[derive(Deserialize)]
struct RawOption {
    value: u8,
    label: String,
}

#[derive(Deserialize)]
struct RawDark {
    instruction: String,
    interlude_title: String,
    interlude_text: String,
    scale: RawScale,
}

#[derive(Deserialize)]
struct RawScoring {
    traits: RawTraits,
    norms: RawNorms,
    correlations: RawCorrelations,
    weights: RawWeights,
    tuning: Tuning,
    calibration: RawCalibration,
    extended: RawExtended,
}

#[derive(Deserialize)]
struct RawExtended {
    traits: RawTraits,
    norms: RawNorms,
    correlations: RawCorrelations,
    weights: RawWeights,
    calibration: RawCalibration,
    shadow: ShadowRules,
}

#[derive(Deserialize)]
struct RawTraits {
    order: Vec<String>,
    names: HashMap<String, String>,
}

#[derive(Deserialize)]
struct RawNorms {
    mean: Vec<f32>,
    sd: Vec<f32>,
}

#[derive(Deserialize)]
struct RawCorrelations {
    matrix: Vec<Vec<f32>>,
}

#[derive(Deserialize)]
struct RawWeights {
    gryffindor: Vec<f32>,
    hufflepuff: Vec<f32>,
    ravenclaw: Vec<f32>,
    slytherin: Vec<f32>,
}

#[derive(Deserialize)]
struct RawCalibration {
    offsets: [f32; HOUSES],
}

// ── The validated domain ────────────────────────────────────────────────────────────────────────

/// Scoring constants shared by both modes.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Tuning {
    /// Softmax temperature of the displayed match percentages.
    pub tau: f32,
    /// A top-two gap below this is a Hatstall.
    pub hatstall_margin: f32,
    pub z_clamp: f32,
}

/// Thresholds of the Shadow Side panel (02 §11.7).
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct ShadowRules {
    pub faint_below: f32,
    pub strong_from: f32,
    pub gryffindor_borrowed_courage_if_bravery_z_below: f32,
}

/// Everything that differs between Standard and Extended scoring.
///
/// Arrays always hold ten traits. In Standard mode the last three are neutral padding with a
/// weight of zero, so one code path scores both modes.
#[derive(Debug, Clone)]
pub struct ModeScoring {
    pub trait_count: usize,
    pub norm_mean: [f32; TRAITS],
    pub norm_sd: [f32; TRAITS],
    /// L2-normalised per house.
    pub weights: [[f32; TRAITS]; HOUSES],
    pub offsets: [f32; HOUSES],
    /// `trait_count` × `trait_count`. Used only by the calibrator.
    pub correlations: Vec<Vec<f32>>,
}

/// Wording of the 5-point scale and its instruction.
#[derive(Debug, Clone)]
pub struct Scale {
    pub labels: [String; 5],
    pub instruction: String,
}

#[derive(Debug, Clone)]
pub struct HatQuestion {
    pub title: String,
    pub prompt: String,
    pub note: String,
    pub options: Vec<(Choice, String)>,
}

#[derive(Debug, Clone)]
pub struct Interlude {
    pub title: String,
    pub text: String,
}

/// All validated data. Loaded once at startup.
#[derive(Debug, Clone)]
pub struct Domain {
    pub stem: String,
    /// The 40 Standard items in display order (FR-03).
    pub items: Vec<Item>,
    /// The 27 SD3 items in published order (FR-23).
    pub dark_items: Vec<Item>,
    pub standard_scale: Scale,
    pub dark_scale: Scale,
    pub hat_question: HatQuestion,
    pub interlude: Interlude,
    pub trait_names: [String; TRAITS],
    /// Dutch readers know the houses by other names (CR-006). In `House` order.
    pub(super) house_names: [String; HOUSES],
    pub tuning: Tuning,
    pub shadow: ShadowRules,
    pub standard: ModeScoring,
    pub extended: ModeScoring,
    pub content: Content,
}

impl Domain {
    /// The house's name in this language. `House::name` is always the English one.
    pub fn house_name(&self, house: &House) -> &str {
        &self.house_names[house.index()]
    }

    /// Loads and validates the embedded data files, in English.
    pub fn load() -> Result<Self, DataError> {
        Self::from_toml(ITEMS_TOML, SCORING_TOML, CONTENT_TOML)
    }

    /// The same items and scoring with the texts of another language (CR-006).
    pub fn load_in(lang: Lang) -> Result<Self, DataError> {
        let Some([items, content]) = translated_files(lang) else {
            return Self::load();
        };
        let in_this_language = |error: &DataError| DataError::Invalid(format!("{lang:?}: {error}"));
        let mut domain =
            Self::from_toml(ITEMS_TOML, SCORING_TOML, content).map_err(|e| in_this_language(&e))?;
        let translation: Translation = toml::from_str(items)
            .map_err(|e| DataError::Parse(format!("{lang:?} items.toml: {}", e.message())))?;
        translation
            .apply(&mut domain)
            .map_err(|e| in_this_language(&e))?;
        Ok(domain)
    }

    /// The real items and scoring with other copy.
    #[cfg(test)]
    pub(super) fn with_content(content: &str) -> Result<Self, DataError> {
        Self::from_toml(ITEMS_TOML, SCORING_TOML, content)
    }

    fn from_toml(items: &str, scoring: &str, content: &str) -> Result<Self, DataError> {
        let parse_error = |file: &str, error: toml::de::Error| {
            DataError::Parse(format!("{file}: {}", error.message()))
        };
        let items: RawItems = toml::from_str(items).map_err(|e| parse_error("items.toml", e))?;
        let scoring: RawScoring =
            toml::from_str(scoring).map_err(|e| parse_error("scoring.toml", e))?;
        let content: RawContent =
            toml::from_str(content).map_err(|e| parse_error("content.toml", e))?;
        Self::validate(items, scoring, content)
    }

    /// The only way to build a `Domain`, so an unchecked one cannot exist.
    fn validate(
        raw: RawItems,
        scoring: RawScoring,
        content: RawContent,
    ) -> Result<Self, DataError> {
        validate_tuning(&scoring.tuning, &scoring.extended.shadow)?;
        let trait_names = trait_names(&scoring)?;
        let options = hat_options(raw.hat_question.options)?;

        let standard = mode_scoring(
            "standard",
            STANDARD_TRAITS,
            &scoring.traits.order,
            &scoring.norms,
            &scoring.weights,
            scoring.calibration.offsets,
            scoring.correlations.matrix,
        )?;
        let extended = mode_scoring(
            "extended",
            TRAITS,
            &scoring.extended.traits.order,
            &scoring.extended.norms,
            &scoring.extended.weights,
            scoring.extended.calibration.offsets,
            scoring.extended.correlations.matrix,
        )?;

        Ok(Self {
            content: Content::validate(content, &standard, &extended)?,
            stem: raw.stem,
            items: item_block(
                raw.items,
                1,
                STANDARD_ITEMS,
                &STANDARD_COUNTS,
                0,
                &raw.sources,
            )?,
            dark_items: item_block(
                raw.dark_items,
                STANDARD_ITEMS + 1,
                DARK_ITEMS,
                &DARK_COUNTS,
                STANDARD_TRAITS,
                &raw.sources,
            )?,
            standard_scale: Scale {
                labels: raw.scale.labels,
                instruction: raw.instruction,
            },
            dark_scale: Scale {
                labels: raw.dark.scale.labels,
                instruction: raw.dark.instruction,
            },
            hat_question: HatQuestion {
                title: raw.hat_question.title,
                prompt: raw.hat_question.prompt,
                note: raw.hat_question.note,
                options,
            },
            interlude: Interlude {
                title: raw.dark.interlude_title,
                text: raw.dark.interlude_text,
            },
            trait_names,
            house_names: House::ALL.map(|house| house.name().to_owned()),
            tuning: scoring.tuning,
            shadow: scoring.extended.shadow,
            standard,
            extended,
        })
    }

    pub const fn scoring(&self, mode: Mode) -> &ModeScoring {
        match mode {
            Mode::Standard => &self.standard,
            Mode::Extended => &self.extended,
        }
    }
}

fn validate_tuning(tuning: &Tuning, shadow: &ShadowRules) -> Result<(), DataError> {
    ensure(tuning.tau > 0.0, "tau must be positive")?;
    ensure(tuning.z_clamp > 0.0, "z_clamp must be positive")?;
    ensure(
        tuning.hatstall_margin >= 0.0,
        "hatstall_margin must not be negative",
    )?;
    ensure(
        shadow.faint_below < shadow.strong_from,
        "shadow thresholds must be ascending",
    )
}

fn trait_names(scoring: &RawScoring) -> Result<[String; TRAITS], DataError> {
    let mut names: [String; TRAITS] = Default::default();
    for t in Trait::ALL {
        let name = scoring
            .traits
            .names
            .get(t.key())
            .or_else(|| scoring.extended.traits.names.get(t.key()));
        match name {
            Some(name) => names[t.index()].clone_from(name),
            None => return invalid(format!("trait {} has no name", t.key())),
        }
    }
    Ok(names)
}

fn hat_options(raw: Vec<RawOption>) -> Result<Vec<(Choice, String)>, DataError> {
    let mut seen = [false; HOUSES + 1];
    let mut options = Vec::with_capacity(raw.len());
    for RawOption { value, label } in raw {
        let Some(choice) = Choice::from_byte(value) else {
            return invalid(format!("the Hat's Question has an unknown option {value}"));
        };
        seen[usize::from(value)] = true;
        options.push((choice, label));
    }
    ensure(
        options.len() == seen.len() && seen.iter().all(|&found| found),
        "the Hat's Question must offer each house and \"let the Hat decide\" once",
    )?;
    Ok(options)
}

/// Checks one block of items and returns it in display order.
///
/// `counts` are the expected items per trait, starting at trait index `first_trait`.
fn item_block(
    mut raw: Vec<RawItem>,
    first_order: usize,
    length: usize,
    counts: &[usize],
    first_trait: usize,
    sources: &HashMap<String, RawSource>,
) -> Result<Vec<Item>, DataError> {
    ensure(
        raw.len() == length,
        format!("expected {length} items, found {}", raw.len()),
    )?;
    raw.sort_by_key(|item| item.order);

    let mut found = vec![0; counts.len()];
    let mut items = Vec::with_capacity(length);
    for (position, item) in raw.into_iter().enumerate() {
        let id = item.id;
        ensure(
            item.order == first_order + position,
            format!("item {id}: orders must be unique and without gaps"),
        )?;
        ensure(!item.text.is_empty(), format!("item {id} has no text"))?;

        let key = match item.key.as_str() {
            "+" => Key::Plus,
            "-" => Key::Minus,
            other => return invalid(format!("item {id} has an unknown key {other:?}")),
        };
        let Some(measures) = Trait::from_key(&item.measures) else {
            return invalid(format!("item {id} has an unknown trait {}", item.measures));
        };
        let slot = measures.index().checked_sub(first_trait);
        match slot.and_then(|slot| found.get_mut(slot)) {
            Some(count) => *count += 1,
            None => return invalid(format!("item {id} measures a trait of the other block")),
        }
        let Some(source) = sources.get(&item.source) else {
            return invalid(format!("item {id} has an unknown source {}", item.source));
        };

        items.push(Item {
            id,
            measures,
            key,
            text: item.text,
            source_label: source.label.clone(),
            facet: item.facet,
            translator: None,
            verified: item.verified,
        });
    }
    ensure(
        found == counts,
        format!("items per trait should be {counts:?}, found {found:?}"),
    )?;
    Ok(items)
}

fn mode_scoring(
    name: &str,
    trait_count: usize,
    order: &[String],
    norms: &RawNorms,
    weights: &RawWeights,
    offsets: [f32; HOUSES],
    correlations: Vec<Vec<f32>>,
) -> Result<ModeScoring, DataError> {
    let expected_order = Trait::ALL.iter().take(trait_count).map(|t| t.key());
    ensure(
        order.iter().map(String::as_str).eq(expected_order),
        format!("{name}: unexpected trait order"),
    )?;

    let norm_mean = padded(name, "norms.mean", &norms.mean, trait_count, 0.0)?;
    let norm_sd = padded(name, "norms.sd", &norms.sd, trait_count, 1.0)?;
    ensure(
        norm_sd.iter().all(|&sd| sd > 0.0),
        format!("{name}: every norm sd must be positive"),
    )?;

    let rows = [
        &weights.gryffindor,
        &weights.hufflepuff,
        &weights.ravenclaw,
        &weights.slytherin,
    ];
    let mut normalised = [[0.0; TRAITS]; HOUSES];
    for (target, row) in normalised.iter_mut().zip(rows) {
        *target = padded(name, "weights", row, trait_count, 0.0)?;
        ensure(
            target.iter().any(|&weight| weight != 0.0),
            format!("{name}: a house has no weights"),
        )?;
        stats::l2_normalise(target);
    }

    validate_correlations(name, trait_count, &correlations)?;
    Ok(ModeScoring {
        trait_count,
        norm_mean,
        norm_sd,
        weights: normalised,
        offsets,
        correlations,
    })
}

/// Copies a row of `length` finite numbers into a ten-trait array.
fn padded(
    mode: &str,
    what: &str,
    row: &[f32],
    length: usize,
    padding: f32,
) -> Result<[f32; TRAITS], DataError> {
    ensure(
        row.len() == length && row.iter().all(|value| value.is_finite()),
        format!("{mode}: {what} needs {length} finite numbers per row"),
    )?;
    let mut array = [padding; TRAITS];
    array[..length].copy_from_slice(row);
    Ok(array)
}

fn validate_correlations(name: &str, size: usize, matrix: &[Vec<f32>]) -> Result<(), DataError> {
    ensure(
        matrix.len() == size && matrix.iter().all(|row| row.len() == size),
        format!("{name}: the correlation matrix must be {size} × {size}"),
    )?;
    for (i, row) in matrix.iter().enumerate() {
        ensure(
            row[i] == 1.0,
            format!("{name}: the correlation diagonal must be 1"),
        )?;
        for (j, &value) in row.iter().enumerate() {
            ensure(
                value == matrix[j][i],
                format!("{name}: the correlation matrix must be symmetric"),
            )?;
        }
    }
    ensure(
        stats::cholesky(matrix).is_some(),
        format!("{name}: the correlation matrix must be positive definite"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Loads the real files after one textual change.
    fn load_with(items: (&str, &str), scoring: (&str, &str)) -> Result<Domain, DataError> {
        assert!(ITEMS_TOML.contains(items.0) && SCORING_TOML.contains(scoring.0));
        Domain::from_toml(
            &ITEMS_TOML.replacen(items.0, items.1, 1),
            &SCORING_TOML.replacen(scoring.0, scoring.1, 1),
            CONTENT_TOML,
        )
    }

    #[track_caller]
    fn assert_items_rejected(from: &str, to: &str, expected: &str) {
        let error = load_with((from, to), ("", "")).unwrap_err().to_string();
        assert!(error.contains(expected), "{error}");
    }

    #[track_caller]
    fn assert_scoring_rejected(from: &str, to: &str, expected: &str) {
        let error = load_with(("", ""), (from, to)).unwrap_err().to_string();
        assert!(error.contains(expected), "{error}");
    }

    #[test]
    fn the_committed_data_is_valid() {
        let domain = Domain::load().unwrap();
        assert_eq!(domain.items.len(), STANDARD_ITEMS);
        assert_eq!(domain.dark_items.len(), DARK_ITEMS);
        assert_eq!(domain.standard.trait_count, 7);
        assert_eq!(domain.extended.trait_count, 10);
    }

    // FR-03
    #[test]
    fn items_keep_their_published_order() {
        let domain = Domain::load().unwrap();
        assert_eq!(domain.items[0].id, "E1");
        assert_eq!(domain.items[39].id, "O6");
        assert_eq!(domain.dark_items[0].id, "M1");
        assert_eq!(domain.dark_items[26].id, "P27");
    }

    // C-03
    #[test]
    fn every_item_text_has_been_verified() {
        let domain = Domain::load().unwrap();
        let mut all = domain.items.iter().chain(&domain.dark_items);
        assert!(all.all(|item| item.verified));
    }

    #[test]
    fn exactly_the_published_sd3_items_are_reversed() {
        let domain = Domain::load().unwrap();
        let reversed: Vec<_> = domain
            .dark_items
            .iter()
            .filter(|item| item.key == Key::Minus)
            .map(|item| item.id.as_str())
            .collect();
        assert_eq!(reversed, ["N11", "N15", "N17", "P20", "P25"]);
    }

    #[test]
    fn weight_rows_have_unit_length_and_standard_ignores_the_dark_traits() {
        let domain = Domain::load().unwrap();
        for mode in [Mode::Standard, Mode::Extended] {
            for row in domain.scoring(mode).weights {
                let length: f32 = row.iter().map(|w| w * w).sum();
                assert!((length - 1.0).abs() < 1e-5);
            }
        }
        for row in domain.standard.weights {
            assert_eq!(row[STANDARD_TRAITS..], [0.0; 3]);
        }
    }

    #[test]
    fn broken_items_are_rejected() {
        assert_items_rejected("order = 2\n", "order = 1\n", "unique and without gaps");
        assert_items_rejected(
            "order = 41\ntrait",
            "order = 99\ntrait",
            "unique and without gaps",
        );
        assert_items_rejected("trait = \"E\"", "trait = \"A\"", "items per trait");
        assert_items_rejected("trait = \"E\"", "trait = \"X\"", "unknown trait");
        assert_items_rejected("trait = \"E\"", "trait = \"M\"", "other block");
        assert_items_rejected("key = \"+\"", "key = \"~\"", "unknown key");
        assert_items_rejected("source = \"ipip50\"", "source = \"owl\"", "unknown source");
        assert_items_rejected("{ value = 4,", "{ value = 3,", "Hat's Question");
        assert_items_rejected("{ value = 4,", "{ value = 5,", "unknown option");
        assert_items_rejected("[scale]", "[scales]", "cannot read");
    }

    #[test]
    fn a_missing_item_is_rejected() {
        let last = ITEMS_TOML.rfind("[[dark_items]]").unwrap();
        let error = Domain::from_toml(&ITEMS_TOML[..last], SCORING_TOML, CONTENT_TOML).unwrap_err();
        assert!(error.to_string().contains("expected 27 items, found 26"));
    }

    #[test]
    fn broken_scoring_is_rejected() {
        assert_scoring_rejected("sd   = [0.90,", "sd   = [0.00,", "sd must be positive");
        assert_scoring_rejected("mean = [3.00, ", "mean = [", "7 finite numbers");
        assert_scoring_rejected("gryffindor = [ 0.6,", "gryffindor = [ nan,", "finite");
        assert_scoring_rejected("[ 1.00,  0.20,", "[ 0.90,  0.20,", "diagonal");
        assert_scoring_rejected("[ 1.00,  0.20,", "[ 1.00,  0.30,", "symmetric");
        assert_scoring_rejected("[\"E\", \"A\",", "[\"A\", \"E\",", "trait order");
        assert_scoring_rejected("tau = 0.5", "tau = 0.0", "tau");
        assert_scoring_rejected("strong_from = 1.0", "strong_from = -1.0", "ascending");
        assert_scoring_rejected("P = \"Psychopathy\"", "", "no name");
    }

    #[test]
    fn a_matrix_that_is_not_positive_definite_is_rejected() {
        let impossible = [
            vec![1.0, 0.9, 0.9],
            vec![0.9, 1.0, -0.9],
            vec![0.9, -0.9, 1.0],
        ];
        let error = validate_correlations("test", 3, &impossible).unwrap_err();
        assert!(error.to_string().contains("positive definite"));
    }
}
