### Claude Code
claude code is an effort multiplier
 Feed context into Claude -> Tell Claude to plan a solution -> Ask Claude to implement the solution
 
test driven development workflow
  Feed context into Claude -> Ask Claude to think of some test cases for the new feature
    -> Ask claude to implement those tests
    -> Ask Claude to write code that passes the tests

Parallelizing Claude Code
Each instance of Claude code get a version of the code base. This is possible using Git worktrees.
- Git worktree is an extension of Git branching functionality. A work tree allows you to create a total copy of your project
inside a new directory on your development machine.
- Each worktree corresponds to a separate branch

Claude code slash commands
```
.claude
  commands
    create_worktree.md
```

### Computer Use
