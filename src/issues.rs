use crate::api;
use crate::reads::{self, Repo};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use squadron_extension_api::{Agent, Request, host};
use std::collections::BTreeMap;

pub const ITEM: &str = "issues";
pub const PANEL: &str = "issues";

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Link {
    pub repo: String,
    pub number: u64,
    pub title: String,
    pub url: String,
    #[serde(default)]
    pub pr: Option<Pr>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Pr {
    pub number: u64,
    pub state: String,
    pub checks: Option<String>,
}

fn load<T: DeserializeOwned + Default>(key: &str) -> T {
    host::state_get(key)
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

fn save<T: Serialize>(key: &str, value: &T) {
    host::state_set(key, Some(&serde_json::to_string(value).unwrap_or_default()));
}

pub fn enabled() -> BTreeMap<String, Vec<String>> {
    load("issues")
}

pub fn set_enabled(folder: &str, repos: Vec<String>) {
    let mut all = enabled();
    if repos.is_empty() {
        all.remove(folder);
    } else {
        all.insert(folder.to_string(), repos);
    }
    save("issues", &all);
    show_item();
}

pub fn show_item() {
    let folders: Vec<String> = enabled().into_keys().collect();
    if let Err(error) = host::set_item_projects(ITEM, &folders) {
        host::log(&format!("issues: {error}"));
    }
}

pub fn links() -> BTreeMap<String, Link> {
    load("links")
}

fn save_links(links: &BTreeMap<String, Link>) {
    save("links", links);
}

pub fn slug_of(url: &str) -> Option<String> {
    let url = url.trim().trim_end_matches('/').trim_end_matches(".git");
    let rest = [
        "https://github.com/",
        "http://github.com/",
        "ssh://git@github.com/",
        "git@github.com:",
        "git://github.com/",
    ]
    .iter()
    .find_map(|prefix| url.strip_prefix(prefix))
    .or_else(|| url.split_once("@github.com/").map(|(_, rest)| rest))?;
    let mut parts = rest.split('/');
    let (owner, name) = (parts.next()?, parts.next()?);
    (parts.next().is_none() && !owner.is_empty() && !name.is_empty())
        .then(|| format!("{owner}/{name}"))
}

fn git(dir: &str, args: &[&str]) -> Option<String> {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let out = host::exec("git", &args, Some(dir)).ok()?;
    (out.code == 0)
        .then(|| out.stdout.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn remote(dir: &str) -> Option<String> {
    slug_of(&git(dir, &["remote", "get-url", "origin"])?)
}

pub fn repos_of(folder: &str) -> Vec<String> {
    enabled()
        .remove(folder)
        .or_else(|| remote(folder).map(|r| vec![r]))
        .unwrap_or_default()
}

fn names(list: &Value, key: &str) -> Vec<String> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v[key].as_str().map(str::to_string))
        .collect()
}

pub fn issue_of(slug: &str, v: &Value) -> Value {
    json!({
        "repo": slug,
        "number": v["number"],
        "title": v["title"],
        "url": v["html_url"],
        "state": v["state"],
        "labels": names(&v["labels"], "name"),
        "assignees": names(&v["assignees"], "login"),
        "author": v["user"]["login"],
        "created": v["created_at"],
        "comments": v["comments"],
        "body": v["body"],
    })
}

fn login(repo: &Repo) -> String {
    api::rest(&repo.via, "/user")
        .ok()
        .and_then(|u| u["login"].as_str().map(str::to_string))
        .unwrap_or_default()
}

fn agent_rows() -> BTreeMap<(String, u64), Value> {
    let open: BTreeMap<String, (String, String)> = host::agents()
        .unwrap_or_default()
        .into_iter()
        .map(|s| (s.agent.id, (s.agent.name, s.status)))
        .collect();
    links()
        .into_iter()
        .filter_map(|(id, link)| {
            let (name, status) = open.get(&id)?;
            Some((
                (link.repo.to_lowercase(), link.number),
                json!({ "id": id, "name": name, "status": status, "pr": link.pr }),
            ))
        })
        .collect()
}

const ISSUE_FIELDS: &str = "number title url state body createdAt author { login } labels(first: 20) { nodes { name } } assignees(first: 20) { nodes { login } } comments { totalCount }";

fn rest_shape(v: &Value) -> Value {
    json!({
        "number": v["number"],
        "title": v["title"],
        "html_url": v["url"],
        "state": v["state"].as_str().unwrap_or_default().to_lowercase(),
        "body": v["body"],
        "created_at": v["createdAt"],
        "user": v["author"],
        "labels": v["labels"]["nodes"],
        "assignees": v["assignees"]["nodes"],
        "comments": v["comments"]["totalCount"],
    })
}

fn issues_of(
    repo: &Repo,
    names: &[String],
    closed: bool,
) -> Result<(String, BTreeMap<String, Vec<Value>>), String> {
    let (states, first) = if closed {
        ("CLOSED", 50)
    } else {
        ("OPEN", 100)
    };
    let fields: String = names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            format!(
                "r{i}: repository(owner: {}, name: {}) {{ issues(states: {states}, first: {first}, orderBy: {{field: UPDATED_AT, direction: DESC}}) {{ pageInfo {{ hasNextPage }} nodes {{ {ISSUE_FIELDS} }} }} }} ",
                json!(repo.owner),
                json!(name)
            )
        })
        .collect();
    let data = api::graphql(
        &repo.via,
        &format!("query {{ viewer {{ login }} {fields}}}"),
        json!({}),
    )?;
    let mut found = BTreeMap::new();
    for (i, name) in names.iter().enumerate() {
        let slug = format!("{}/{name}", repo.owner);
        let issues = &data[format!("r{i}")]["issues"];
        let rows = if !closed && issues["pageInfo"]["hasNextPage"] == true {
            api::every(
                &repo.via,
                &format!("/repos/{slug}/issues?state=open&sort=updated"),
            )?
            .into_iter()
            .filter(|v| v["pull_request"].is_null())
            .collect()
        } else {
            issues["nodes"]
                .as_array()
                .into_iter()
                .flatten()
                .map(rest_shape)
                .collect()
        };
        found.insert(slug, rows);
    }
    let me = data["viewer"]["login"].as_str().unwrap_or_default();
    Ok((me.to_string(), found))
}

pub fn list(folder: &str, closed: bool) -> Result<Value, String> {
    let repos = repos_of(folder);
    let agents = agent_rows();
    let mut owners: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for slug in &repos {
        let (owner, name) = slug
            .split_once('/')
            .ok_or_else(|| format!("{slug} is not a GitHub repository."))?;
        owners.entry(owner.into()).or_default().push(name.into());
    }
    let mut me = String::new();
    let mut by_repo = BTreeMap::new();
    for (owner, names) in &owners {
        let (who, found) = reads::on(owner, &names[0], |repo| issues_of(repo, names, closed))?;
        if me.is_empty() {
            me = who;
        }
        by_repo.extend(found);
    }
    let mut issues = Vec::new();
    for slug in &repos {
        for v in by_repo.get(slug).into_iter().flatten() {
            let mut issue = issue_of(slug, v);
            if let Some(agent) = v["number"]
                .as_u64()
                .and_then(|n| agents.get(&(slug.to_lowercase(), n)))
            {
                issue["agent"] = agent.clone();
            }
            issues.push(issue);
        }
    }
    if !closed {
        badge(folder, issues.len());
    }
    Ok(json!({ "type": "list", "closed": closed, "repos": repos, "me": me, "issues": issues }))
}

pub fn badge(folder: &str, count: usize) {
    let badge = (count > 0).then(|| count.to_string());
    host::set_project_badge(ITEM, folder, badge.as_deref());
}

pub fn count(slug: &str) -> Result<u64, String> {
    reads::on_slug(slug, |repo| {
        let found = api::rest(
            &repo.via,
            &format!(
                "/search/issues?q=repo:{}+is:issue+is:open&per_page=1",
                repo.slug()
            ),
        )?;
        Ok(found["total_count"].as_u64().unwrap_or_default())
    })
}

pub fn counts() {
    for (folder, repos) in enabled() {
        let total: u64 = repos.iter().filter_map(|r| count(r).ok()).sum();
        badge(&folder, total as usize);
    }
}

pub fn detail(slug: &str, number: u64) -> Result<Value, String> {
    reads::on_slug(slug, |repo| {
        let path = format!("/repos/{}/issues/{number}", repo.slug());
        let found = api::rest_as(&repo.via, &path, api::FULL)?;
        let comments = api::every_as(&repo.via, &format!("{path}/comments"), api::FULL)?;
        let mut issue = issue_of(slug, &found);
        issue["html"] = found["body_html"].clone();
        issue["me"] = json!(login(repo));
        issue["thread"] = comments
            .iter()
            .map(|c| json!({ "author": c["user"]["login"], "created": c["created_at"], "body": c["body"], "html": c["body_html"] }))
            .collect();
        if let Some(agent) = agent_rows().remove(&(slug.to_lowercase(), number)) {
            issue["agent"] = agent;
        }
        Ok(issue)
    })
}

const IMAGE_HOSTS: [&str; 3] = [
    "https://private-user-images.githubusercontent.com/",
    "https://user-images.githubusercontent.com/",
    "https://camo.githubusercontent.com/",
];

fn image_urls(issue: &Value) -> Vec<String> {
    let thread = issue["thread"].as_array().into_iter().flatten();
    let mut urls: Vec<String> = std::iter::once(issue)
        .chain(thread)
        .filter_map(|v| v["html"].as_str())
        .flat_map(|html| html.split("<img ").skip(1))
        .filter_map(|tag| {
            tag.split_once(" src=\"")?
                .1
                .split_once('"')
                .map(|(src, _)| src.replace("&amp;", "&"))
        })
        .filter(|src| IMAGE_HOSTS.iter().any(|host| src.starts_with(host)))
        .collect();
    urls.dedup();
    urls
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | (*b as u32) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= chunk.len() {
                ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char
            } else {
                '='
            });
        }
    }
    out
}

pub fn images(issue: &Value) -> Value {
    image_urls(issue)
        .into_iter()
        .filter_map(|url| {
            let request = Request {
                method: "GET".into(),
                url: url.clone(),
                headers: vec![("User-Agent".into(), "squadron-github".into())],
                body: None,
            };
            let found = host::fetch_bytes(&request)
                .ok()
                .filter(|r| r.status == 200)?;
            let kind = found
                .headers
                .iter()
                .find(|(name, _)| name.eq_ignore_ascii_case("content-type"))?
                .1
                .clone();
            kind.starts_with("image/").then(|| {
                (
                    url,
                    json!(format!("data:{kind};base64,{}", base64(&found.body))),
                )
            })
        })
        .collect::<serde_json::Map<_, _>>()
        .into()
}

pub fn pulls(slug: &str) -> Result<Value, String> {
    reads::on_slug(slug, |repo| {
        let found = api::rest(
            &repo.via,
            &format!("/repos/{}/pulls?state=open&per_page=30", repo.slug()),
        )?;
        Ok(found
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| json!({ "number": p["number"], "title": p["title"] }))
            .collect())
    })
}

pub fn comment(slug: &str, number: u64, body: &str) -> Result<Value, String> {
    reads::on_slug(slug, |repo| {
        api::send(
            &repo.via,
            "POST",
            &format!("/repos/{}/issues/{number}/comments", repo.slug()),
            &json!({ "body": body }),
        )
    })
}

pub fn set_state(slug: &str, number: u64, closed: bool) -> Result<Value, String> {
    let body = if closed {
        json!({ "state": "closed", "state_reason": "completed" })
    } else {
        json!({ "state": "open" })
    };
    reads::on_slug(slug, |repo| {
        api::send(
            &repo.via,
            "PATCH",
            &format!("/repos/{}/issues/{number}", repo.slug()),
            &body,
        )
    })
}

pub fn assign(slug: &str, number: u64, on: bool) -> Result<Value, String> {
    reads::on_slug(slug, |repo| {
        let me = login(repo);
        api::send(
            &repo.via,
            if on { "POST" } else { "DELETE" },
            &format!("/repos/{}/issues/{number}/assignees", repo.slug()),
            &json!({ "assignees": [me] }),
        )
    })
}

pub fn exists(slug: &str) -> Result<String, String> {
    reads::on_slug(slug, |repo| {
        let found = api::rest(&repo.via, &format!("/repos/{}", repo.slug()))?;
        Ok(found["full_name"].as_str().unwrap_or(slug).to_string())
    })
}

pub fn markdown(issue: &Value) -> String {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let labels = names_list(&issue["labels"]);
    let mut out = format!(
        "# #{} {}\n\n{} · {} · opened by {} on {}{}\n{}\n\n{}\n",
        issue["number"],
        text(&issue["title"]),
        text(&issue["repo"]),
        text(&issue["state"]),
        text(&issue["author"]),
        text(&issue["created"]),
        if labels.is_empty() {
            String::new()
        } else {
            format!(" · labels: {labels}")
        },
        text(&issue["url"]),
        text(&issue["body"]).trim(),
    );
    let thread = issue["thread"].as_array().cloned().unwrap_or_default();
    if !thread.is_empty() {
        out.push_str("\n## Comments\n");
        for c in thread {
            out.push_str(&format!(
                "\n**{}** · {}\n\n{}\n",
                text(&c["author"]),
                text(&c["created"]),
                text(&c["body"]).trim()
            ));
        }
    }
    out
}

fn names_list(list: &Value) -> String {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn draft(issue: &Value) -> Value {
    let number = issue["number"].as_u64().unwrap_or_default();
    let title = issue["title"].as_str().unwrap_or_default();
    let repo = issue["repo"].as_str().unwrap_or_default();
    json!({
        "name": title,
        "text": format!(
            "Resolve GitHub issue #{number} of {repo}: {title}.\n\nOnce your pull request is open, comment on the issue with its link using the github_comment tool."
        ),
        "context": format!("<ticket source=\"github\" key=\"#{number}\">\n{}</ticket>", markdown(issue)),
        "link": { "key": format!("#{number}"), "title": title, "url": issue["url"] },
    })
}

pub fn give(agent: &Agent, slug: &str, number: u64) -> Result<(), String> {
    let issue = detail(slug, number)?;
    let id = host::open_new_agent(&agent.id, &draft(&issue).to_string());
    let mut drafts: BTreeMap<String, Link> = load("drafts");
    drafts.insert(id, link_of(&issue));
    save("drafts", &drafts);
    Ok(())
}

fn link_of(issue: &Value) -> Link {
    Link {
        repo: issue["repo"].as_str().unwrap_or_default().into(),
        number: issue["number"].as_u64().unwrap_or_default(),
        title: issue["title"].as_str().unwrap_or_default().into(),
        url: issue["url"].as_str().unwrap_or_default().into(),
        pr: None,
    }
}

pub fn draft_ended(draft: &str, agent: Option<&Agent>) {
    let mut drafts: BTreeMap<String, Link> = load("drafts");
    let Some(link) = drafts.remove(draft) else {
        return;
    };
    save("drafts", &drafts);
    if let Some(agent) = agent {
        let mut all = links();
        all.insert(agent.id.clone(), link);
        save_links(&all);
    }
}

pub fn chips(link: &Link) -> Value {
    match &link.pr {
        Some(pr) if pr.state != "closed" => json!([]),
        _ => json!([{ "key": format!("#{}", link.number), "title": link.title, "url": link.url }]),
    }
}

pub fn follow(agent: &Agent) {
    let mut all = links();
    let Some(link) = all.get(&agent.id).cloned() else {
        return;
    };
    let branch = host::agents()
        .unwrap_or_default()
        .into_iter()
        .find(|s| s.agent.id == agent.id)
        .and_then(|s| s.branch)
        .or_else(|| git(&agent.dir, &["branch", "--show-current"]));
    let Some(branch) = branch else { return };
    let pr = match reads::on_slug(&link.repo, |repo| reads::pull(repo, &branch)) {
        Ok(found) => found.map(|p| Pr {
            number: p.number,
            state: p.state,
            checks: p.checks,
        }),
        Err(error) => return host::log(&format!("issues: {error}")),
    };
    if pr == link.pr {
        return;
    }
    let next = Link { pr, ..link };
    host::set_agent_chips(&agent.id, &chips(&next).to_string());
    all.insert(agent.id.clone(), next);
    save_links(&all);
}

#[derive(Deserialize)]
struct ToolInput {
    #[serde(default)]
    repo: Option<String>,
    #[serde(default)]
    number: Option<u64>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    comment: Option<String>,
    #[serde(default)]
    reopen: bool,
    #[serde(default)]
    closed: bool,
}

pub fn tool(name: &str, input: &str, agent: Option<Agent>) -> Result<String, String> {
    let input: ToolInput = serde_json::from_str(if input.trim().is_empty() { "{}" } else { input })
        .map_err(|e| format!("Bad input: {e}"))?;
    let folder = agent
        .as_ref()
        .map(|a| a.project.clone())
        .unwrap_or_default();
    let repo = match input.repo.clone() {
        Some(repo) => repo,
        None => repos_of(&folder)
            .into_iter()
            .next()
            .ok_or("This project has no GitHub remote: pass repo as owner/name.")?,
    };
    let number = || input.number.ok_or("Give the issue number.");
    match name {
        "issues" => {
            let found = reads::on_slug(&repo, |r| {
                let path = format!(
                    "/repos/{}/issues?state={}&sort=updated&per_page=100",
                    r.slug(),
                    if input.closed { "closed" } else { "open" }
                );
                api::rest(&r.via, &path)
            })?;
            let rows: Vec<String> = found
                .as_array()
                .into_iter()
                .flatten()
                .filter(|v| v["pull_request"].is_null())
                .map(|v| {
                    let i = issue_of(&repo, v);
                    let labels = names_list(&i["labels"]);
                    let assignees = names_list(&i["assignees"]);
                    format!(
                        "- #{} {}{}{}",
                        i["number"],
                        i["title"].as_str().unwrap_or_default(),
                        if labels.is_empty() {
                            String::new()
                        } else {
                            format!(" [{labels}]")
                        },
                        if assignees.is_empty() {
                            String::new()
                        } else {
                            format!(" → {assignees}")
                        },
                    )
                })
                .collect();
            Ok(if rows.is_empty() {
                format!(
                    "{repo} has no {} issue.",
                    if input.closed { "closed" } else { "open" }
                )
            } else {
                format!("{} issues of {repo}:\n{}", rows.len(), rows.join("\n"))
            })
        }
        "issue" => Ok(markdown(&detail(&repo, number()?)?)),
        "comment" => {
            let body = input
                .body
                .as_deref()
                .filter(|b| !b.trim().is_empty())
                .ok_or("Give the comment body.")?;
            let posted = comment(&repo, number()?, body)?;
            Ok(format!(
                "Commented on {repo}#{}: {}",
                number()?,
                posted["html_url"].as_str().unwrap_or_default()
            ))
        }
        "close" => {
            let n = number()?;
            if let Some(body) = input.comment.as_deref().filter(|b| !b.trim().is_empty()) {
                comment(&repo, n, body)?;
            }
            set_state(&repo, n, !input.reopen)?;
            Ok(format!(
                "{} {repo}#{n}.",
                if input.reopen { "Reopened" } else { "Closed" }
            ))
        }
        _ => Err(format!("This extension has no tool {name}.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_base64() {
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64(b"M"), "TQ==");
        assert_eq!(base64(b""), "");
    }

    #[test]
    fn finds_the_github_images_of_an_issue_and_its_comments() {
        let issue = json!({
            "html": "<p><a href=\"x\"><img width=\"3\" alt=\"image\" src=\"https://private-user-images.githubusercontent.com/1/a.png?jwt=j&amp;x=1\" style=\"\"></a><img src=\"https://evil.example/b.png\"></p>",
            "thread": [{ "html": "<img alt=\"\" src=\"https://camo.githubusercontent.com/c\">" }, { "html": null }]
        });
        assert_eq!(
            image_urls(&issue),
            [
                "https://private-user-images.githubusercontent.com/1/a.png?jwt=j&x=1",
                "https://camo.githubusercontent.com/c"
            ]
        );
    }

    #[test]
    fn reads_a_graphql_issue_like_a_rest_one() {
        let node = json!({
            "number": 7, "title": "Bug", "url": "https://github.com/o/r/issues/7", "state": "OPEN",
            "body": "b", "createdAt": "2026-12-11T14:22:51Z", "author": { "login": "ada" },
            "labels": { "nodes": [{ "name": "bug" }] }, "assignees": { "nodes": [{ "login": "bob" }] },
            "comments": { "totalCount": 3 }
        });
        let issue = issue_of("o/r", &rest_shape(&node));
        assert_eq!(
            issue,
            json!({
                "repo": "o/r", "number": 7, "title": "Bug", "url": "https://github.com/o/r/issues/7",
                "state": "open", "labels": ["bug"], "assignees": ["bob"], "author": "ada",
                "created": "2026-12-11T14:22:51Z", "comments": 3, "body": "b"
            })
        );
    }

    #[test]
    fn reads_the_repository_of_a_github_remote() {
        for url in [
            "https://github.com/akki-team/squadron.git",
            "https://github.com/akki-team/squadron",
            "git@github.com:akki-team/squadron.git",
            "ssh://git@github.com/akki-team/squadron.git",
            "https://user@github.com/akki-team/squadron.git\n",
        ] {
            assert_eq!(slug_of(url).as_deref(), Some("akki-team/squadron"), "{url}");
        }
        assert_eq!(slug_of("https://gitlab.com/a/b.git"), None);
        assert_eq!(slug_of("https://github.com/a"), None);
        assert_eq!(slug_of("https://github.com/a/b/c"), None);
    }

    #[test]
    fn keeps_the_issue_chip_until_a_pull_request_is_open_or_merged() {
        let mut link = Link {
            repo: "a/b".into(),
            number: 209,
            title: "Export".into(),
            url: "https://github.com/a/b/issues/209".into(),
            pr: None,
        };
        assert_eq!(chips(&link)[0]["key"], "#209");
        for (state, kept) in [("open", false), ("merged", false), ("closed", true)] {
            link.pr = Some(Pr {
                number: 231,
                state: state.into(),
                checks: None,
            });
            assert_eq!(chips(&link).as_array().unwrap().len() == 1, kept, "{state}");
        }
    }

    #[test]
    fn writes_an_issue_as_markdown_and_a_draft_linked_to_it() {
        let issue = json!({
            "repo": "a/b", "number": 209, "title": "Export", "state": "open", "author": "ml",
            "created": "2026-12-01T10:00:00Z", "labels": ["enhancement"], "url": "https://github.com/a/b/issues/209",
            "body": "Export as markdown.", "thread": [{ "author": "ad", "created": "2026-12-02T10:00:00Z", "body": "Cut long results." }]
        });
        let text = markdown(&issue);
        assert!(text.starts_with("# #209 Export\n"), "{text}");
        assert!(text.contains("labels: enhancement"), "{text}");
        assert!(text.contains("**ad**"), "{text}");
        let d = draft(&issue);
        assert_eq!(d["link"]["key"], "#209");
        assert!(
            d["context"]
                .as_str()
                .unwrap()
                .starts_with("<ticket source=\"github\" key=\"#209\">")
        );
    }

    #[test]
    fn leaves_pull_requests_out_and_keeps_what_the_panel_shows() {
        let v = json!({ "number": 3, "title": "T", "html_url": "u", "state": "open", "labels": [{ "name": "bug" }],
            "assignees": [{ "login": "qb" }], "user": { "login": "ml" }, "created_at": "c", "comments": 2, "body": null });
        let i = issue_of("a/b", &v);
        assert_eq!(i["labels"], json!(["bug"]));
        assert_eq!(i["assignees"], json!(["qb"]));
        assert_eq!(i["author"], "ml");
    }
}
