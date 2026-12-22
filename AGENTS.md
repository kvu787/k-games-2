# READMEs

- You must read all README.md files.
- Treat all README.md files in this repo are part of this AGENTS.md.

# Where to find certain things on this machine

- Various programs: `%UserProfile%\Program\`
- Various external repositories: `%UserProfile%\RepositoryExternal\`

# Tools

The tools you can use include but are not limited to "[Stuff that the development machine should have](README.md#stuff-that-the-development-machine-should-have)".

# Ignore human notes

You must ignore `human_notes.md`.

# Git

- Never modify any Git remotes.
- When merging into main, always use `--no-ff`.
- Commits:
  - Avoid difficult-to-review "mega-commits".
  - When it makes sense, split work into multiple commits to make it easier to review.
  - Optimize commits for human review and understanding.
  - After you make changes, commit them. There's no need to ask the user for permission to commit.
- Branches and worktrees:
  - Run `git lfs checkout` after creating a new worktree.
  - I often use the feature in agent desktop apps in which each new session uses a new branch and worktree.
    - However, a problem I've observed is that sometimes agents reuse old branches or worktree.
    - Another problem is that sometimes agents create a worktree but not a new branch and instead use Git's weird "detached" thing.
    - So, when creating a new worktree for a new session, you must:
      - Never reuse an old branch+worktree.
      - Always create a proper branch.
      - Create a name that is human readable and uses a UUID, and use that exact name for both the worktree folder and the branch.
