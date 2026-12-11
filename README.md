# GitHub

A [Squadron](https://github.com/akki-team/squadron) extension that brings the pull requests and GitHub Actions runs of your GitHub projects into Squadron.

## Use

In Settings › Extensions › GitHub, add one account per owner of your repositories, you or an organization, each with a [fine-grained personal access token](https://github.com/settings/personal-access-tokens/new) for that owner:

- Repository permissions: Pull requests, Contents and Issues in read and write, Workflows in read and write, Actions and Commit statuses in read.
- Organization permissions: Members in read, to show the teams asked to review.

A [classic token](https://github.com/settings/tokens/new?scopes=repo,read:org,workflow&description=Squadron) with the `repo`, `read:org` and `workflow` scopes works too, where the organization allows it. **Test the connection** checks a token before you save it.

Without an account, or when none reaches a repository, the extension goes through the [GitHub CLI](https://cli.github.com) once you ran `gh auth login`. Organizations that refuse classic tokens often accept it. **Use the GitHub CLI**, in the extension's options, turns this off.

For each repository, the extension remembers the account, or the CLI, that reached it.

Every project whose `origin` is on `github.com` then gets, in Squadron:

- the pull request of each agent's branch, and chips for the pull request links in conversations;
- the pull requests to review, yours and the others, with their checks, reviewers and conflicts;
- reviews with line comments, a summary and a verdict, replies to remarks, merges with the method you pick among those the repository and its branch rules allow, or your default one, and the head branch deleted when the repository's setting says so, and title and description changes, from you or from an agent;
- the GitHub Actions runs, with a notification when one ends.

Issues are turned on per project, in the **Issues** section of Settings › Extensions › GitHub: **Add issues** on a project, and its agents get an **Issues** button that opens the issues of its remote, and of any other repository you add to it. From there, read an issue, comment it, link a pull request, assign it to yourself, close or reopen it, or give it to an agent: Squadron opens New agent linked to the issue, and the agent shows the issue until it opens its pull request. Agents can also list, read, comment and close the issues of their project with the `github_issues`, `github_issue`, `github_comment` and `github_close` tools.

## What it asks Squadron for

- HTTPS requests to `api.github.com`, GitHub's API.
- HTTPS requests to `private-user-images.githubusercontent.com`, `user-images.githubusercontent.com` and `camo.githubusercontent.com`, to show the images of an issue and its comments in the Issues panel.
- Running `gh`, the GitHub CLI: the extension only runs `gh api`, to reach GitHub with the CLI's sign in when no account can.
- Running `git`, only `git remote get-url origin` and `git branch --show-current` in a project or an agent folder, to know its GitHub repository and the branch whose pull request replaces the issue on an agent.
- Reading the agents and their projects, to show which agent works on an issue, and showing an agent, for **Go to agent**.
- GitHub accounts: each token stays in the system keyring. Squadron adds it to the requests to GitHub, and the extension never reads it.
  - Pull requests and Contents read and write the pull requests, their comments and reviews, and merge them.
  - Issues reads, comments, assigns, closes and reopens the issues.
  - Workflows lets a merge go through when the pull request changes a workflow file.
  - Actions and Commit statuses show the runs and the checks.
  - Members shows the teams asked to review.

## Build

```sh
rustup target add wasm32-wasip2
cargo build --release --target wasm32-wasip2
cargo test
```

CI checks the formatting of every push and pull request with `cargo fmt --check`.
