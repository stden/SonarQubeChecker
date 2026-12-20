use clap::ValueEnum;
use once_cell::sync::Lazy;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
pub struct Translations {
    pub en: HashMap<String, String>,
    pub ru: HashMap<String, String>,
}

pub static TRANSLATIONS: Lazy<Translations> = Lazy::new(|| {
    let yaml_content = include_str!("../translations.yaml");
    serde_yaml::from_str(yaml_content).unwrap_or_else(|_| {
        let en = [
            (TranslationKey::ReportTitle, "SonarQube Analysis Report"),
            (TranslationKey::Generated, "Generated"),
            (TranslationKey::Project, "Project"),
            (TranslationKey::LastAnalysis, "Last Analysis"),
            (TranslationKey::LatestIssues, "Latest Issues"),
            (TranslationKey::NoAnalysis, "No analysis available"),
            (TranslationKey::NoOpenIssues, "No open issues found."),
            (TranslationKey::Severity, "Severity"),
            (TranslationKey::Message, "Message"),
            (TranslationKey::Component, "Component"),
            (TranslationKey::Line, "Line"),
        ]
        .into_iter()
        .map(|(key, text)| (key.as_str().to_owned(), text.to_owned()))
        .collect();
        let ru = HashMap::new();

        Translations { en, ru }
    })
});

#[derive(Debug, Clone, Copy, ValueEnum, PartialEq)]
pub enum Language {
    En,
    Ru,
}

impl Language {
    #[allow(dead_code, clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "ru" => Language::Ru,
            _ => Language::En,
        }
    }
}

pub(crate) enum TranslationKey {
    ReportTitle,
    Generated,
    Project,
    LastAnalysis,
    LatestIssues,
    NoAnalysis,
    NoOpenIssues,
    Severity,
    Message,
    Component,
    Line,
}

impl TranslationKey {
    fn as_str(&self) -> &'static str {
        match self {
            Self::ReportTitle => "report_title",
            Self::Generated => "generated",
            Self::Project => "project",
            Self::LastAnalysis => "last_analysis",
            Self::LatestIssues => "latest_issues",
            Self::NoAnalysis => "no_analysis_available",
            Self::NoOpenIssues => "no_open_issues",
            Self::Severity => "severity",
            Self::Message => "message",
            Self::Component => "component",
            Self::Line => "line",
        }
    }

    pub(crate) fn translate(self, language: &Language) -> String {
        get_translation(self.as_str(), language)
    }
}

pub fn get_translation(key: &str, language: &Language) -> String {
    let translations = match language {
        Language::En => &TRANSLATIONS.en,
        Language::Ru => &TRANSLATIONS.ru,
    };

    translations
        .get(key)
        .or_else(|| TRANSLATIONS.en.get(key))
        .cloned()
        .unwrap_or_else(|| key.to_string())
}
