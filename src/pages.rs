use crate::issues::{self, PANEL};
use serde_json::{Value, json};
use squadron_extension_api::{Agent, host};

fn post(message: Value) {
    host::panel_post(PANEL, &message.to_string());
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

pub fn panel(agent: Option<Agent>, message: &Value) {
    let kind = text(&message["type"]);
    if let Err(error) = panel_answer(agent, &kind, message) {
        post(json!({ "type": "error", "for": kind, "message": crate::api::plain(error) }));
    }
}

fn panel_answer(agent: Option<Agent>, kind: &str, m: &Value) -> Result<(), String> {
    let agent = agent.ok_or("No agent for this panel.")?;
    let repo = text(&m["repo"]);
    let number = m["number"].as_u64().unwrap_or_default();
    let issue = |repo: &str| -> Result<(), String> {
        let found = issues::detail(repo, number)?;
        post(json!({ "type": "issue", "issue": found }));
        let images = issues::images(&found);
        if images.as_object().is_some_and(|m| !m.is_empty()) {
            post(json!({ "type": "images", "number": number, "images": images }));
        }
        Ok(())
    };
    match kind {
        "ready" | "refresh" => {
            post(json!({ "type": "loading" }));
            post(issues::list(&agent.project, m["closed"] == true)?);
        }
        "open" => issue(&repo)?,
        "give" => issues::give(&agent, &repo, number)?,
        "goto" => host::show_agent(&text(&m["agent"]))?,
        "assign" => {
            issues::assign(&repo, number, m["on"] == true)?;
            issue(&repo)?;
        }
        "state" => {
            issues::set_state(&repo, number, m["closed"] == true)?;
            issue(&repo)?;
        }
        "comment" => {
            issues::comment(&repo, number, &text(&m["body"]))?;
            if m["close"] == true {
                issues::set_state(&repo, number, true)?;
            }
            issue(&repo)?;
        }
        "pulls" => post(json!({ "type": "pulls", "pulls": issues::pulls(&repo)? })),
        _ => {}
    }
    Ok(())
}

pub fn settings(message: &Value) {
    let answer = match text(&message["type"]).as_str() {
        "ready" => Ok(()),
        "set" => {
            let repos = message["repos"]
                .as_array()
                .into_iter()
                .flatten()
                .map(text)
                .collect();
            return issues::set_enabled(&text(&message["folder"]), repos);
        }
        "add" => add(&text(&message["folder"]), &text(&message["repo"])),
        "count" => {
            let repo = text(&message["repo"]);
            let n = issues::count(&repo).ok();
            return host::settings_post(
                &json!({ "type": "count", "repo": repo, "n": n }).to_string(),
            );
        }
        _ => return,
    };
    match answer.and_then(|_| projects()) {
        Ok(projects) => {
            host::settings_post(&json!({ "type": "settings", "projects": projects }).to_string())
        }
        Err(error) => host::settings_post(
            &json!({ "type": "error", "message": crate::api::plain(error) }).to_string(),
        ),
    }
}

fn add(folder: &str, repo: &str) -> Result<(), String> {
    let slug = issues::slug_of(&format!("https://github.com/{}", repo.trim()))
        .ok_or_else(|| format!("{repo} is not owner/name."))?;
    let found = issues::exists(&slug)?;
    let mut repos = issues::enabled().remove(folder).unwrap_or_default();
    if !repos.iter().any(|r| r.eq_ignore_ascii_case(&found)) {
        repos.push(found);
    }
    issues::set_enabled(folder, repos);
    Ok(())
}

fn projects() -> Result<Vec<Value>, String> {
    let enabled = issues::enabled();
    Ok(host::project_tabs()?
        .into_iter()
        .filter_map(|tab| {
            let remote = issues::remote(&tab.dir);
            let repos = enabled.get(&tab.dir).cloned().unwrap_or_default();
            (remote.is_some() || !repos.is_empty()).then(|| {
                json!({ "folder": tab.dir, "name": tab.name, "color": tab.color, "remote": remote, "repos": repos })
            })
        })
        .collect())
}
