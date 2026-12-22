use crate::http;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModSource {
    #[default]
    Modrinth,
    CurseForge,
}

#[derive(Clone, Debug, Default)]
pub struct ModHit {
    pub source: ModSource,
    pub id: String,
    pub slug: String,
    pub name: String,
    pub author: String,
    pub description: String,
    pub icon_url: String,
    pub category: String,
    pub downloads: u64,
}

#[derive(Clone, Debug, Default)]
pub struct ModFile {
    pub url: String,
    pub filename: String,
    pub version: String,
    pub size: u64,
}

impl ModFile {
    pub fn valid(&self) -> bool {
        !self.url.is_empty() && !self.filename.is_empty()
    }
}

/// One downloadable build of a project, shown in the version picker.
#[derive(Clone, Debug, Default)]
pub struct ModVersionInfo {
    pub name: String,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub channel: String,
    pub downloads: u64,
    pub file: ModFile,
}

#[derive(Clone, Debug, Default)]
pub struct ModDetails {
    pub mod_hit: ModHit,
    pub body: String,
    pub gallery: Vec<String>,
    pub categories: Vec<String>,
    pub license: String,
    pub source_url: String,
    pub followers: u64,
}

#[derive(Debug, Deserialize)]
struct SearchResponse {
    hits: Vec<SearchHit>,
}

#[derive(Debug, Deserialize)]
struct SearchHit {
    project_id: String,
    slug: String,
    title: String,
    #[serde(default)]
    author: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    icon_url: String,
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    downloads: u64,
}

#[derive(Debug, Deserialize)]
struct ProjectResponse {
    id: String,
    slug: String,
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    icon_url: String,
    #[serde(default)]
    downloads: u64,
    #[serde(default)]
    followers: u64,
    #[serde(default)]
    body: String,
    #[serde(default)]
    source_url: String,
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    gallery: Vec<GalleryImage>,
    #[serde(default)]
    license: serde_json::Value,
}

#[derive(Debug, Deserialize)]
struct GalleryImage {
    url: String,
}

#[derive(Debug, Deserialize)]
struct VersionResponse {
    #[serde(default)]
    version_number: String,
    #[serde(default)]
    game_versions: Vec<String>,
    #[serde(default)]
    loaders: Vec<String>,
    #[serde(default)]
    version_type: String,
    #[serde(default)]
    downloads: u64,
    #[serde(default)]
    dependencies: Vec<VersionDependency>,
    #[serde(default)]
    files: Vec<VersionFile>,
}

#[derive(Debug, Deserialize)]
struct VersionDependency {
    #[serde(default)]
    project_id: Option<String>,
    #[serde(default)]
    version_id: Option<String>,
    #[serde(default)]
    dependency_type: Option<String>,
}

#[derive(Clone, Debug)]
pub struct ResolvedMod {
    pub project_id: String,
    pub file: ModFile,
}

#[derive(Debug, Deserialize)]
struct VersionFile {
    url: String,
    filename: String,
    #[serde(default)]
    size: u64,
    #[serde(default = "yes")]
    primary: bool,
}

fn yes() -> bool {
    true
}

pub fn loaders_for(loader: &str) -> Vec<&'static str> {
    match loader.to_ascii_lowercase().as_str() {
        "" | "vanilla" => Vec::new(),
        "ornithe" => vec!["ornithe", "fabric"],
        "fabric" => vec!["fabric"],
        "paper" | "spigot" | "bukkit" => vec!["paper", "spigot", "bukkit"],
        "quilt" => vec!["quilt", "fabric"],
        "forge" => vec!["forge"],
        "neoforge" => vec!["neoforge"],
        _ => Vec::new(),
    }
}

/// Extract a Minecraft version and mod loader from a natural-language prompt,
/// falling back to the active profile when either value was not mentioned.
pub fn prompt_target(
    prompt: &str,
    default_version: &str,
    default_loader: &str,
) -> (String, String) {
    let version = prompt
        .split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .find(|token| is_version_token(token))
        .unwrap_or(default_version)
        .to_string();

    let normalized = prompt.to_ascii_lowercase().replace("neo forge", "neoforge");
    let words: Vec<_> = normalized
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let loader = [
        "neoforge", "fabric", "forge", "quilt", "ornithe", "paper", "vanilla",
    ]
    .into_iter()
    .find(|loader| words.contains(loader))
    .unwrap_or(default_loader)
    .to_string();

    (version, loader)
}

fn json_array(values: &[&str]) -> String {
    let body = values
        .iter()
        .map(|v| format!("\"{}\"", v))
        .collect::<Vec<_>>()
        .join(",");
    format!("[{}]", body)
}

pub fn search(
    query: &str,
    version: &str,
    loader: &str,
    project_type: &str,
    limit: usize,
) -> Result<Vec<ModHit>, String> {
    let mut facets = format!("[[\"project_type:{}\"]", project_type);
    if !version.is_empty() {
        facets.push_str(&format!(",[\"versions:{}\"]", version));
    }
    let loaders = loaders_for(loader);
    // Resource packs and shaders are not tied to a mod loader: adding a
    // "categories:fabric" facet would hide every one of them.
    let loader_matters = !matches!(project_type, "resourcepack" | "shader");
    if !loaders.is_empty() && loader_matters {
        let categories: Vec<String> = loaders
            .iter()
            .map(|l| format!("categories:{}", l))
            .collect();
        let refs: Vec<&str> = categories.iter().map(String::as_str).collect();
        facets.push(',');
        facets.push_str(&json_array(&refs));
    }
    facets.push(']');

    let mut url = format!(
        "https://api.modrinth.com/v2/search?limit={}&index=relevance&facets={}",
        limit,
        urlencoding::encode(&facets)
    );
    if !query.is_empty() {
        url.push_str(&format!("&query={}", urlencoding::encode(query)));
    }
    let body = http::get_text(&url)?;
    let parsed: SearchResponse =
        serde_json::from_str(&body).map_err(|e| format!("search response: {}", e))?;
    Ok(parsed
        .hits
        .into_iter()
        .map(|hit| ModHit {
            source: ModSource::Modrinth,
            id: hit.project_id,
            slug: hit.slug,
            name: hit.title,
            author: hit.author,
            description: hit.description,
            icon_url: hit.icon_url,
            category: hit.categories.first().cloned().unwrap_or_default(),
            downloads: hit.downloads,
        })
        .collect())
}

/// Turn a natural-language request into a small set of focused Modrinth searches.
/// This stays honest about what it is: deterministic prompt matching, not a remote LLM.
fn add_prompt_query(queries: &mut Vec<String>, query: &str) {
    if !queries
        .iter()
        .any(|existing| existing.eq_ignore_ascii_case(query))
    {
        queries.push(query.to_string());
    }
}

fn is_version_token(token: &str) -> bool {
    let parts: Vec<_> = token.split('.').collect();
    (2..=4).contains(&parts.len())
        && parts.iter().all(|part| {
            !part.is_empty() && part.len() <= 3 && part.bytes().all(|byte| byte.is_ascii_digit())
        })
}

fn prompt_subject(prompt: &str) -> String {
    let normalized = prompt.to_ascii_lowercase().replace("neo forge", "neoforge");
    normalized
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '.')
        .filter(|token| {
            !token.is_empty()
                && !is_version_token(token)
                && !matches!(
                    *token,
                    "minecraft"
                        | "mc"
                        | "java"
                        | "edition"
                        | "version"
                        | "loader"
                        | "fabric"
                        | "forge"
                        | "neoforge"
                        | "quilt"
                        | "ornithe"
                        | "paper"
                        | "vanilla"
                )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn prompt_queries(prompt: &str) -> Vec<String> {
    let subject = prompt_subject(prompt);
    let lower = subject.to_lowercase();
    let has_any = |words: &[&str]| words.iter().any(|word| lower.contains(word));
    let mut queries = Vec::new();

    if has_any(&[
        "fps",
        "performance",
        "boost",
        "lag",
        "optimi",
        "smooth",
        "faster",
        "rendimiento",
        "prestazioni",
        "performance",
        "от лаг",
        "фпс",
        "оптимизац",
    ]) {
        for query in [
            "sodium",
            "lithium",
            "ferritecore",
            "entity culling",
            "immediatelyfast",
            "modernfix",
            "fabric api",
        ] {
            add_prompt_query(&mut queries, query);
        }
    }
    if has_any(&[
        "farm", "farming", "crop", "food", "cozy", "уют", "ферм", "еда", "agricol", "coltiv",
        "fattoria",
    ]) {
        for query in ["farming", "crops", "food", "animals"] {
            add_prompt_query(&mut queries, query);
        }
    }
    if has_any(&[
        "explor",
        "adventure",
        "biome",
        "dungeon",
        "structure",
        "explor",
        "авантюр",
        "приключ",
        "исслед",
        "подземел",
        "biomi",
    ]) {
        for query in ["exploration", "structures", "dungeons", "biomes"] {
            add_prompt_query(&mut queries, query);
        }
    }
    if has_any(&[
        "magic",
        "spell",
        "wizard",
        "маг",
        "заклин",
        "stregon",
        "incantesim",
    ]) {
        for query in ["magic", "spells"] {
            add_prompt_query(&mut queries, query);
        }
    }
    if has_any(&[
        "tech",
        "machine",
        "industry",
        "automation",
        "техник",
        "машин",
        "автоматизац",
        "tecnolog",
        "macchin",
    ]) {
        for query in ["technology", "machines"] {
            add_prompt_query(&mut queries, query);
        }
    }
    if has_any(&[
        "build",
        "building",
        "decor",
        "furniture",
        "стро",
        "декор",
        "мебел",
        "costru",
        "arred",
    ]) {
        for query in ["building", "decoration"] {
            add_prompt_query(&mut queries, query);
        }
    }
    if has_any(&[
        "combat", "weapon", "boss", "pvp", "бой", "оруж", "босс", "combatt", "arma",
    ]) {
        for query in ["combat", "weapons"] {
            add_prompt_query(&mut queries, query);
        }
    }
    if has_any(&["map", "minimap", "waypoint", "карта", "миникарт", "mappa"]) {
        for query in ["map", "waypoint"] {
            add_prompt_query(&mut queries, query);
        }
    }
    if has_any(&[
        "quality of life",
        " qol",
        "utility",
        "utilities",
        "удобств",
        "полезн",
        "utilità",
    ]) {
        for query in ["quality of life", "utility"] {
            add_prompt_query(&mut queries, query);
        }
    }

    // Preserve specific subjects that aren't covered by one of the broad themes
    // above (e.g. "dragons" in "dragons and dungeons"). Do this even when a
    // category matched, otherwise the category expansion swallows the subject.
    let stop = [
        "i",
        "want",
        "need",
        "make",
        "build",
        "create",
        "me",
        "please",
        "a",
        "an",
        "the",
        "for",
        "with",
        "and",
        "of",
        "to",
        "my",
        "some",
        "mod",
        "mods",
        "modpack",
        "pack",
        "minecraft",
        "minecrafta",
        "per",
        "con",
        "una",
        "un",
        "il",
        "lo",
        "la",
        "di",
        "da",
        "mi",
        "voglio",
        "fammi",
        "мне",
        "хочу",
        "сделай",
        "модпак",
        "моды",
        "для",
        "и",
        "в",
        "на",
        "fps",
        "performance",
        "boost",
        "lag",
        "optimi",
        "smooth",
        "faster",
        "rendimiento",
        "prestazioni",
        "от",
        "фпс",
        "оптимизац",
        "farm",
        "farming",
        "crop",
        "crops",
        "food",
        "cozy",
        "уют",
        "ферм",
        "еда",
        "agricol",
        "coltiv",
        "fattoria",
        "explor",
        "exploration",
        "adventure",
        "biome",
        "biomes",
        "dungeon",
        "dungeons",
        "structure",
        "structures",
        "авантюр",
        "приключ",
        "исслед",
        "подземел",
        "biomi",
        "magic",
        "spell",
        "spells",
        "wizard",
        "маг",
        "заклин",
        "stregon",
        "incantesim",
        "tech",
        "technology",
        "machine",
        "machines",
        "industry",
        "automation",
        "техник",
        "машин",
        "автоматизац",
        "tecnolog",
        "macchin",
        "building",
        "build",
        "decor",
        "decoration",
        "furniture",
        "стро",
        "декор",
        "мебел",
        "costru",
        "arred",
        "combat",
        "weapon",
        "weapons",
        "boss",
        "pvp",
        "бой",
        "оруж",
        "босс",
        "combatt",
        "arma",
        "map",
        "minimap",
        "waypoint",
        "карта",
        "миникарт",
        "mappa",
        "quality",
        "life",
        "qol",
        "utility",
        "utilities",
        "удобств",
        "полезн",
        "utilità",
    ];
    let words: Vec<String> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| word.chars().count() > 2 && !stop.contains(word))
        .take(5)
        .map(str::to_string)
        .collect();
    if !words.is_empty() {
        let subject_queries = std::iter::once(words.join(" "))
            .chain(words.iter().cloned())
            .collect::<Vec<_>>();
        for subject in subject_queries.into_iter().rev() {
            if !queries
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(&subject))
            {
                queries.insert(0, subject);
            }
        }
    } else if queries.is_empty() && !subject.trim().is_empty() {
        add_prompt_query(&mut queries, subject.trim());
    }
    queries.truncate(8);
    queries
}

fn prompt_hit_score(query: &str, hit: &ModHit) -> usize {
    let name = hit.name.to_lowercase();
    let slug = hit.slug.to_lowercase().replace('-', " ").replace('_', " ");
    let description = hit.description.to_lowercase();
    let category = hit.category.to_lowercase();
    query
        .split_whitespace()
        .filter(|term| term.chars().count() > 2)
        .map(|term| {
            let term = term.to_lowercase();
            if slug.contains(&term) {
                12
            } else if name.contains(&term) {
                10
            } else if category.contains(&term) {
                4
            } else if description.contains(&term) {
                1
            } else {
                0
            }
        })
        .sum()
}

/// Search every focused query concurrently, merge duplicate projects, and rank
/// only projects that actually match a requested term. Avoids auto-picking
/// unrelated top downloads when a literal natural-language query has no hits.
pub fn search_prompt(prompt: &str, version: &str, loader: &str) -> Result<Vec<ModHit>, String> {
    let queries = prompt_queries(prompt);
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        for query in queries {
            let send = send.clone();
            let version = version.to_string();
            let loader = loader.to_string();
            scope.spawn(move || {
                let result = search(&query, &version, &loader, "mod", 12).map(|hits| (query, hits));
                let _ = send.send(result);
            });
        }
    });
    drop(send);

    let mut ranked = std::collections::HashMap::<String, (usize, ModHit)>::new();
    let mut first_error = None;
    for result in receive {
        match result {
            Ok((query, hits)) => {
                for hit in hits {
                    let score = prompt_hit_score(&query, &hit);
                    if score == 0 {
                        continue;
                    }
                    ranked
                        .entry(hit.id.clone())
                        .and_modify(|entry| {
                            entry.0 = entry.0.max(score);
                            if hit.downloads > entry.1.downloads {
                                entry.1 = hit.clone();
                            }
                        })
                        .or_insert((score, hit));
                }
            }
            Err(error) => {
                if first_error.is_none() {
                    first_error = Some(error);
                }
            }
        }
    }
    if ranked.is_empty() {
        return if let Some(error) = first_error {
            Err(error)
        } else {
            Ok(Vec::new())
        };
    }
    let mut ranked: Vec<_> = ranked.into_values().collect();
    ranked.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.downloads.cmp(&a.1.downloads))
    });
    Ok(ranked.into_iter().take(24).map(|(_, hit)| hit).collect())
}

/// Version endpoint URL with the game-version and loader filters applied.
fn versions_url(project: &str, version: &str, loader: &str) -> String {
    let mut url = format!(
        "https://api.modrinth.com/v2/project/{}/version",
        urlencoding::encode(project)
    );
    let mut params = Vec::new();
    if !version.is_empty() {
        params.push(format!(
            "game_versions={}",
            urlencoding::encode(&json_array(&[version]))
        ));
    }
    let loaders = loaders_for(loader);
    if !loaders.is_empty() {
        params.push(format!(
            "loaders={}",
            urlencoding::encode(&json_array(&loaders))
        ));
    }
    if !params.is_empty() {
        url.push('?');
        url.push_str(&params.join("&"));
    }
    url
}

/// Every build of a project, newest first, each with its own file.
pub fn versions(project: &str, version: &str, loader: &str) -> Result<Vec<ModVersionInfo>, String> {
    let body = http::get_text(&versions_url(project, version, loader))?;
    let versions: Vec<VersionResponse> =
        serde_json::from_str(&body).map_err(|e| format!("versions response: {}", e))?;
    Ok(versions
        .into_iter()
        .filter_map(|version| {
            let file = version
                .files
                .iter()
                .find(|f| f.primary)
                .or_else(|| version.files.first())?;
            Some(ModVersionInfo {
                name: version.version_number.clone(),
                game_versions: version.game_versions,
                loaders: version.loaders,
                channel: version.version_type,
                downloads: version.downloads,
                file: ModFile {
                    url: file.url.clone(),
                    filename: file.filename.clone(),
                    version: version.version_number,
                    size: file.size,
                },
            })
        })
        .collect())
}

fn first_file(version: &VersionResponse) -> Option<ModFile> {
    let file = version
        .files
        .iter()
        .find(|file| file.primary)
        .or_else(|| version.files.first())?;
    Some(ModFile {
        url: file.url.clone(),
        filename: file.filename.clone(),
        version: version.version_number.clone(),
        size: file.size,
    })
}

pub fn latest_file(project: &str, version: &str, loader: &str) -> Result<ModFile, String> {
    let url = versions_url(project, version, loader);
    let body = http::get_text(&url)?;
    let versions: Vec<VersionResponse> =
        serde_json::from_str(&body).map_err(|e| format!("versions response: {}", e))?;
    versions.iter().find_map(first_file).ok_or_else(|| {
        format!(
            "No compatible file for Minecraft {} with {}",
            version, loader
        )
    })
}

/// Resolve selected projects and their required Modrinth dependencies. The
/// returned order places dependencies before the mods that require them.
pub fn resolve_required(
    projects: &[String],
    game_version: &str,
    loader: &str,
) -> Result<Vec<ResolvedMod>, String> {
    let mut seen = std::collections::HashSet::new();
    let mut resolved = Vec::new();
    for project in projects {
        resolve_project(
            Some(project),
            None,
            game_version,
            loader,
            &mut seen,
            &mut resolved,
        )?;
    }
    Ok(resolved)
}

fn compatible(version: &VersionResponse, game_version: &str, loader: &str) -> bool {
    if !game_version.is_empty() && !version.game_versions.iter().any(|v| v == game_version) {
        return false;
    }
    let wanted = loaders_for(loader);
    wanted.is_empty()
        || version
            .loaders
            .iter()
            .any(|actual| wanted.contains(&actual.as_str()))
}

fn resolve_project(
    project_id: Option<&str>,
    version_id: Option<&str>,
    game_version: &str,
    loader: &str,
    seen: &mut std::collections::HashSet<String>,
    resolved: &mut Vec<ResolvedMod>,
) -> Result<(), String> {
    let key = project_id
        .map(str::to_string)
        .or_else(|| version_id.map(|id| format!("version:{id}")))
        .ok_or_else(|| "Modrinth dependency has no project or version id".to_string())?;
    if !seen.insert(key.clone()) {
        return Ok(());
    }

    let url = if let Some(version_id) = version_id {
        format!(
            "https://api.modrinth.com/v2/version/{}",
            urlencoding::encode(version_id)
        )
    } else {
        versions_url(project_id.unwrap(), game_version, loader)
    };
    let version: VersionResponse = http::get_json(&url)?;
    if !compatible(&version, game_version, loader) {
        return Err(format!(
            "Required dependency {} has no build for Minecraft {} with {}",
            project_id.unwrap_or(&key),
            game_version,
            loader
        ));
    }
    let file = first_file(&version).ok_or_else(|| {
        format!(
            "Modrinth project {} has no downloadable file",
            project_id.unwrap_or(&key)
        )
    })?;

    for dependency in &version.dependencies {
        if dependency
            .dependency_type
            .as_deref()
            .is_some_and(|kind| kind != "required")
        {
            continue;
        }
        if dependency.project_id.is_some() || dependency.version_id.is_some() {
            resolve_project(
                dependency.project_id.as_deref(),
                dependency.version_id.as_deref(),
                game_version,
                loader,
                seen,
                resolved,
            )?;
        }
    }

    resolved.push(ResolvedMod {
        project_id: project_id.unwrap_or(&key).to_string(),
        file,
    });
    Ok(())
}

#[cfg(test)]
mod prompt_tests {
    use super::{prompt_hit_score, prompt_queries, prompt_target, ModHit};

    #[test]
    fn performance_prompts_expand_to_specific_optimizers() {
        let queries = prompt_queries("make me an FPS boost modpack");
        assert!(queries.iter().any(|q| q == "sodium"));
        assert!(queries.iter().any(|q| q == "lithium"));
        assert!(queries.iter().any(|q| q == "entity culling"));
    }

    #[test]
    fn cozy_farming_prompts_find_focused_catalog_terms() {
        let queries = prompt_queries("cozy farming modpack");
        assert!(queries.iter().any(|q| q == "farming"));
        assert!(queries.iter().any(|q| q == "animals"));
        assert!(!queries.iter().any(|q| q == "cozy farming modpack"));
    }

    #[test]
    fn custom_prompts_keep_searchable_subjects_and_drop_filler() {
        let queries = prompt_queries("please make me dragons and dungeons");
        assert!(queries.iter().any(|q| q.contains("dragon")));
        assert!(queries.iter().any(|q| q == "dungeons"));
        assert!(!queries.iter().any(|q| q.contains("please")));
    }

    #[test]
    fn prompt_version_and_loader_override_active_profile() {
        assert_eq!(
            prompt_target(
                "Build this for Minecraft 1.20.1 with NeoForge",
                "26.3",
                "fabric"
            ),
            ("1.20.1".into(), "neoforge".into())
        );
        assert_eq!(
            prompt_target("Fabric 26.3 FPS pack", "1.21.1", "forge"),
            ("26.3".into(), "fabric".into())
        );
    }

    #[test]
    fn prompt_queries_skip_version_and_loader_metadata() {
        let queries = prompt_queries("1.20.1 NeoForge dragon modpack");
        assert!(queries.iter().any(|query| query.contains("dragon")));
        assert!(!queries.iter().any(|query| query.contains("1.20.1")));
        assert!(!queries.iter().any(|query| query.contains("neoforge")));
    }

    #[test]
    fn prompt_without_target_keeps_active_profile() {
        assert_eq!(
            prompt_target("cozy farming pack", "1.21.1", "quilt"),
            ("1.21.1".into(), "quilt".into())
        );
    }

    #[test]
    fn irrelevant_popular_projects_do_not_get_auto_selected() {
        let hit = ModHit {
            name: "Popular FPS Booster".into(),
            slug: "popular-fps-booster".into(),
            description: "A tool for screenshots".into(),
            ..Default::default()
        };
        assert_eq!(prompt_hit_score("sodium", &hit), 0);
    }
}

pub fn details(hit: &ModHit) -> Result<ModDetails, String> {
    let url = format!(
        "https://api.modrinth.com/v2/project/{}",
        urlencoding::encode(&hit.id)
    );
    let body = http::get_text(&url)?;
    let project: ProjectResponse =
        serde_json::from_str(&body).map_err(|e| format!("project response: {}", e))?;
    let license = project
        .license
        .get("name")
        .and_then(|v| v.as_str())
        .or_else(|| project.license.get("id").and_then(|v| v.as_str()))
        .unwrap_or("")
        .to_string();
    let source_url = if project.source_url.is_empty() {
        format!(
            "https://modrinth.com/mod/{}",
            if project.slug.is_empty() {
                &hit.slug
            } else {
                &project.slug
            }
        )
    } else {
        project.source_url
    };
    let mut mod_hit = hit.clone();
    mod_hit.name = project.title;
    mod_hit.description = project.description;
    mod_hit.icon_url = project.icon_url;
    mod_hit.downloads = project.downloads;
    Ok(ModDetails {
        mod_hit,
        body: project.body,
        gallery: project.gallery.into_iter().map(|i| i.url).collect(),
        categories: project.categories,
        license,
        source_url,
        followers: project.followers,
    })
}
