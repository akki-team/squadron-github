# Changelog

## 0.8.0 · 2026-12-14

- An agent waiting for a pull request that GitHub merges by itself (auto-merge) shows as a background task instead of waiting for you (Squadron 0.91)

## 0.7.0 · 2026-12-11

- The Issues panel shows the description and comments of an issue formatted as on GitHub: headings, lists, code, links and images
- The extension asks again for its network access: it now loads the images of issues from GitHub

## 0.6.1 · 2026-12-11

- The Issues panel opens much faster when a project follows several repositories
- Issues settings: picking a repository keeps your search, Enter adds the first match, and adding one no longer reloads every project

## 0.6.0 · 2026-12-11

- Squadron can post a bug report from Settings › Troubleshooting straight to its GitHub repository as an issue, with your GitHub account or the GitHub CLI

## 0.5.0 · 2026-12-11

- GitHub issues, turned on per project in Settings › Extensions › GitHub: an Issues button opens the issues of the project's repository, with those assigned to you first
- Read an issue and its comments, comment it, link a pull request, assign it to yourself, close or reopen it from the panel
- Give an issue to an agent: New agent opens linked to it, and the agent's pull request replaces the issue on its card once it is open
- Agents can list, read, comment and close the issues of their project with the github_issues, github_issue, github_comment and github_close tools

## 0.4.1 · 2026-11-23

- A pull request you already reviewed keeps your verdict in the list to review, instead of showing as waiting for you while GitHub's search still lists you as requested

## 0.4.0 · 2026-11-20

- Open a pull request from Squadron for an agent's pushed branch, as a draft where the repository allows drafts, with a clear message when one is already open or the branch has no new commit

## 0.3.0 · 2026-11-20

- Merging a pull request uses the method you pick in Squadron, among those the repository and its base branch rules allow
- Squadron tells before a merge whether GitHub will delete the head branch, from the repository's "Automatically delete head branches" setting, and when a protected branch is kept

## 0.2.0 · 2026-11-19

- GitHub Actions runs name the pull request they check, so Squadron shows its number and title on the run and files it under PR checks

## 0.1.1 · 2026-11-19

- GitHub Actions runs show again for projects that go through the GitHub CLI
- Merging a pull request uses a method the repository and its base branch rules allow, when your default one is not allowed

## 0.1.0 · 2026-11-18

- Pull requests of your GitHub projects in Squadron: the pull request of each agent's branch, the ones to review, yours and the others, with their checks, reviewers and conflicts
- Reviews with line comments, a summary and a verdict, replies to remarks, resolved threads shown and resolved from Squadron, merges with the repository's default method, and title and description changes
- GitHub Actions runs of each project, with a notification when one ends
- Chips for GitHub pull request links in conversations
- One GitHub account per owner, with a fine-grained token checked before it is saved; without one, the GitHub CLI is used
