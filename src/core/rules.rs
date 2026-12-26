use std::fs;
use std::path::Path;

use crate::core::config::CustomRule;
use crate::core::types::Ecosystem;

#[derive(Debug, Clone, Copy)]
pub enum MarkerRequirement {
    AnyFile(&'static [&'static str]),
    AnyFileOrExtension {
        files: &'static [&'static str],
        extension: &'static str,
    },
    AllDirs(&'static [&'static str]),
}

#[derive(Debug, Clone, Copy)]
pub struct ArtifactRule {
    pub ecosystem: Ecosystem,
    pub target_dirs: &'static [&'static str],
    pub marker: MarkerRequirement,
}

pub const RULES: &[ArtifactRule] = &[
    ArtifactRule {
        ecosystem: Ecosystem::Node,
        target_dirs: &["node_modules", ".next", ".nuxt", "dist"],
        marker: MarkerRequirement::AnyFile(&["package.json"]),
    },
    ArtifactRule {
        ecosystem: Ecosystem::Rust,
        target_dirs: &["target"],
        marker: MarkerRequirement::AnyFile(&["Cargo.toml"]),
    },
    ArtifactRule {
        ecosystem: Ecosystem::Python,
        target_dirs: &[".venv", "venv", "__pycache__", ".pytest_cache"],
        marker: MarkerRequirement::AnyFileOrExtension {
            files: &["pyproject.toml", "requirements.txt"],
            extension: "py",
        },
    },
    ArtifactRule {
        ecosystem: Ecosystem::Unity,
        target_dirs: &["Library", "Temp", "Obj"],
        marker: MarkerRequirement::AllDirs(&["Assets", "ProjectSettings"]),
    },
    ArtifactRule {
        ecosystem: Ecosystem::Java,
        target_dirs: &["build", ".gradle"],
        marker: MarkerRequirement::AnyFile(&["pom.xml", "build.gradle", "build.gradle.kts"]),
    },
];

pub fn is_candidate_dir_name(name: &str) -> bool {
    RULES.iter().any(|rule| rule.target_dirs.contains(&name))
}

pub fn is_candidate_dir_name_with_custom(name: &str, custom_rules: &[CustomRule]) -> bool {
    is_candidate_dir_name(name)
        || custom_rules
            .iter()
            .any(|rule| rule.target_dirs.iter().any(|target| target == name))
}

pub fn validate_marker(parent: &Path, marker: MarkerRequirement) -> bool {
    match marker {
        MarkerRequirement::AnyFile(files) => files.iter().any(|file| parent.join(file).is_file()),
        MarkerRequirement::AnyFileOrExtension { files, extension } => {
            if files.iter().any(|file| parent.join(file).is_file()) {
                return true;
            }
            let Ok(entries) = fs::read_dir(parent) else {
                return false;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file()
                    && path.extension().and_then(|ext| ext.to_str()) == Some(extension)
                {
                    return true;
                }
            }
            false
        }
        MarkerRequirement::AllDirs(dirs) => dirs.iter().all(|dir| parent.join(dir).is_dir()),
    }
}

pub fn match_artifact(dir_path: &Path) -> Option<Ecosystem> {
    let name = dir_path.file_name()?.to_str()?;
    let parent = dir_path.parent()?;

    for rule in RULES {
        if rule.target_dirs.contains(&name) && validate_marker(parent, rule.marker) {
            return Some(rule.ecosystem);
        }
    }

    None
}

pub fn match_artifact_with_custom(
    dir_path: &Path,
    custom_rules: &[CustomRule],
) -> Option<Ecosystem> {
    if let Some(ecosystem) = match_artifact(dir_path) {
        return Some(ecosystem);
    }

    let name = dir_path.file_name()?.to_str()?;
    let parent = dir_path.parent()?;

    for rule in custom_rules {
        if rule.project_markers.is_empty() {
            continue;
        }
        let name_matches = rule.target_dirs.iter().any(|target| target == name);
        let marker_matches = rule
            .project_markers
            .iter()
            .any(|marker| parent.join(marker).exists());
        if name_matches && marker_matches {
            return Some(Ecosystem::Custom);
        }
    }

    None
}
