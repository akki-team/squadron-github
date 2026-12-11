use serde_json::{Value, json};
use squadron_extension_api::forge::{
    self, BranchArgs, CreateArgs, Input, MergeArgs, NoArgs, NumberArgs, PostArgs, ReplyArgs,
    ResolveArgs, UpdateArgs,
};
use squadron_extension_api::{Account, Agent, Extension, squadron_extension};

mod api;
mod issues;
mod pages;
mod pulls;
mod reads;
mod writes;

use reads::Repo;

struct GitHub;

fn on_repo<A, T>(
    input: &str,
    work: impl Fn(&Repo, &A) -> Result<T, String>,
) -> Result<String, String>
where
    A: Default + serde::de::DeserializeOwned,
    T: serde::Serialize,
{
    let asked: Input<A> = forge::input(input)?;
    let (owner, name) = reads::owner_and_name(&asked.repo, &asked.groups)?;
    forge::answer(&reads::on(&owner, &name, |repo| work(repo, &asked.args))?)
}

impl Extension for GitHub {
    fn on_event(name: String, agent: Option<Agent>, data: String) {
        let data: Value = serde_json::from_str(&data).unwrap_or_default();
        match name.as_str() {
            "started" => {
                issues::show_item();
                issues::counts();
            }
            "agent.done" => {
                if let Some(agent) = agent {
                    issues::follow(&agent);
                }
            }
            "panel.message" if data["panel"] == issues::PANEL => {
                pages::panel(agent, &data["message"]);
            }
            "settings.message" => pages::settings(&data["message"]),
            "new-agent.started" | "new-agent.closed" => {
                issues::draft_ended(data["draft"].as_str().unwrap_or_default(), agent.as_ref());
            }
            _ => {}
        }
    }

    fn call_tool(name: String, input: String, agent: Option<Agent>) -> Result<String, String> {
        issues::tool(&name, &input, agent).map_err(api::plain)
    }

    fn check_account(account: Account) -> Result<String, String> {
        let me = api::get(&account.id, "/user")?;
        match me.status {
            200 => {
                let user: Value = serde_json::from_str(&me.body).unwrap_or_default();
                let login = user["login"].as_str().unwrap_or_default();
                Ok(json!({
                    "text": { "en": format!("Connected as {login}"), "fr": format!("Connecté en tant que {login}") }
                })
                .to_string())
            }
            401 => Err(json!({
                "title": { "en": "GitHub refused this token", "fr": "GitHub a refusé ce jeton" },
                "detail": { "en": "The token may be wrong, expired or revoked.", "fr": "Le jeton est peut-être faux, expiré ou révoqué." },
                "field": "token"
            })
            .to_string()),
            status => Err(format!("GitHub answered {status}.")),
        }
    }

    fn forge(call: String, input: String) -> Result<String, String> {
        match call.as_str() {
            "pull" => on_repo(&input, |repo, args: &BranchArgs| {
                reads::pull(repo, &args.branch)
            }),
            "numbered" => on_repo(&input, |repo, args: &NumberArgs| {
                reads::numbered(repo, args.number)
            }),
            "lists" => on_repo(&input, |repo, _: &NoArgs| reads::lists(repo)),
            "remarks" => on_repo(&input, |repo, args: &NumberArgs| {
                reads::remarks(repo, args.number)
            }),
            "me" => on_repo(&input, |repo, _: &NoArgs| reads::me(repo)),
            "runs" => on_repo(&input, |repo, _: &NoArgs| reads::runs(repo)),
            "reply" => on_repo(&input, |repo, args: &ReplyArgs| writes::reply(repo, args)),
            "resolve" => on_repo(&input, |repo, args: &ResolveArgs| {
                writes::resolve(repo, args)
            }),
            "post" => on_repo(&input, |repo, args: &PostArgs| writes::post(repo, args)),
            "merge" => on_repo(&input, |repo, args: &MergeArgs| writes::merge(repo, args)),
            "update" => on_repo(&input, |repo, args: &UpdateArgs| writes::update(repo, args)),
            "create" => on_repo(&input, |repo, args: &CreateArgs| writes::create(repo, args)),
            "issue" => on_repo(&input, |repo, args: &writes::IssueArgs| {
                writes::issue(repo, args)
            }),
            _ => Err(forge::unsupported(&call)),
        }
    }
}

squadron_extension!(GitHub);
