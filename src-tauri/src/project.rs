use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const PROJECT_FOLDERS: [&str; 5] = [
    "01-Source",
    "02-Audio",
    "03-Graphics",
    "04-Exports",
    "05-Project",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectManifest {
    pub id: String,
    pub name: String,
    pub aspect_ratio: String,
    pub schema_version: u32,
    pub created_at_unix: u64,
    pub updated_at_unix: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    pub aspect_ratio: String,
    pub path: String,
    pub created_at_unix: u64,
}

pub fn workspace_dir() -> PathBuf {
    dirs::document_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("JNYKX Content Creator")
}

fn now_unix() -> Result<u64, String> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .map_err(|error| format!("System clock is before the Unix epoch: {error}"))
}

fn validate_project_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Project name cannot be empty.".into());
    }
    if name.chars().count() > 60 {
        return Err("Project name must be 60 characters or fewer.".into());
    }
    if name == "." || name == ".." || name.ends_with('.') {
        return Err("Choose a valid project name.".into());
    }
    if !name.chars().all(|character| {
        character.is_alphanumeric() || character == ' ' || character == '-' || character == '_'
    }) {
        return Err(
            "Use letters, numbers, spaces, hyphens or underscores in project names.".into(),
        );
    }
    Ok(name.to_owned())
}

fn validate_aspect_ratio(aspect_ratio: &str) -> Result<(), String> {
    match aspect_ratio {
        "9:16" | "16:9" | "1:1" => Ok(()),
        _ => Err("Aspect ratio must be 9:16, 16:9 or 1:1.".into()),
    }
}

fn write_manifest_atomically(
    project_path: &Path,
    manifest: &ProjectManifest,
) -> Result<(), String> {
    let manifest_path = project_path.join("project.json");
    let temporary_path = project_path.join("project.json.tmp");
    let bytes = serde_json::to_vec_pretty(manifest)
        .map_err(|error| format!("Could not serialize project manifest: {error}"))?;

    fs::write(&temporary_path, bytes)
        .map_err(|error| format!("Could not write project manifest: {error}"))?;
    fs::rename(&temporary_path, &manifest_path)
        .map_err(|error| format!("Could not finalize project manifest: {error}"))?;
    Ok(())
}

pub fn create_project(name: String, aspect_ratio: String) -> Result<ProjectSummary, String> {
    let name = validate_project_name(&name)?;
    validate_aspect_ratio(&aspect_ratio)?;

    let workspace = workspace_dir();
    fs::create_dir_all(&workspace).map_err(|error| {
        format!(
            "Could not create workspace {}: {error}",
            workspace.display()
        )
    })?;

    let project_path = workspace.join(&name);
    fs::create_dir(&project_path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::AlreadyExists {
            format!("A project named '{name}' already exists. Choose another name.")
        } else {
            format!("Could not create project folder: {error}")
        }
    })?;

    let result = (|| {
        for folder in PROJECT_FOLDERS {
            fs::create_dir(project_path.join(folder))
                .map_err(|error| format!("Could not create {folder}: {error}"))?;
        }

        let timestamp = now_unix()?;
        let unique_stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| format!("System clock is before the Unix epoch: {error}"))?
            .as_nanos();
        let id = format!("{unique_stamp}-{}", std::process::id());
        let manifest = ProjectManifest {
            id: id.clone(),
            name: name.clone(),
            aspect_ratio: aspect_ratio.clone(),
            schema_version: 1,
            created_at_unix: timestamp,
            updated_at_unix: timestamp,
        };
        write_manifest_atomically(&project_path, &manifest)?;

        Ok(ProjectSummary {
            id,
            name: name.clone(),
            aspect_ratio: aspect_ratio.clone(),
            path: project_path.display().to_string(),
            created_at_unix: timestamp,
        })
    })();

    if result.is_err() {
        let _ = fs::remove_dir_all(&project_path);
    }
    result
}

pub fn list_projects() -> Result<Vec<ProjectSummary>, String> {
    let workspace = workspace_dir();
    if !workspace.exists() {
        return Ok(Vec::new());
    }

    let entries = fs::read_dir(&workspace)
        .map_err(|error| format!("Could not read workspace {}: {error}", workspace.display()))?;
    let mut projects = Vec::new();

    for entry in entries {
        let entry = entry.map_err(|error| format!("Could not inspect workspace entry: {error}"))?;
        if !entry
            .file_type()
            .map_err(|error| format!("Could not inspect workspace entry: {error}"))?
            .is_dir()
        {
            continue;
        }

        let manifest_path = entry.path().join("project.json");
        let Ok(contents) = fs::read(&manifest_path) else {
            continue;
        };
        let Ok(manifest) = serde_json::from_slice::<ProjectManifest>(&contents) else {
            continue;
        };

        projects.push(ProjectSummary {
            id: manifest.id,
            name: manifest.name,
            aspect_ratio: manifest.aspect_ratio,
            path: entry.path().display().to_string(),
            created_at_unix: manifest.created_at_unix,
        });
    }

    projects.sort_by(|left, right| right.created_at_unix.cmp(&left.created_at_unix));
    Ok(projects)
}

#[cfg(test)]
mod tests {
    use super::{validate_aspect_ratio, validate_project_name};

    #[test]
    fn accepts_supported_project_names() {
        assert_eq!(
            validate_project_name("  Sunday Reel  ").unwrap(),
            "Sunday Reel"
        );
        assert!(validate_project_name("संगीत").is_ok());
        assert!(validate_project_name("Project_01-final").is_ok());
    }

    #[test]
    fn rejects_path_traversal_and_invalid_names() {
        for name in [
            "",
            "  ",
            ".",
            "..",
            "../outside",
            "folder/name",
            "a\\b",
            "name.",
        ] {
            assert!(validate_project_name(name).is_err(), "accepted {name:?}");
        }
    }

    #[test]
    fn only_accepts_supported_aspect_ratios() {
        assert!(validate_aspect_ratio("9:16").is_ok());
        assert!(validate_aspect_ratio("16:9").is_ok());
        assert!(validate_aspect_ratio("1:1").is_ok());
        assert!(validate_aspect_ratio("4:3").is_err());
    }
}
