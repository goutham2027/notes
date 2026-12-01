Workflows and Agents

Workflows
- series of calls to Claude to solve a specific problem through a predetermined series of steps
- Workflow type: Evaluator-Optimizer
  - Input -> Producer -> Grader -> output
    - producer submits to grader
    - grader gives feedback to producer
![Evaluator Optimizer](./evaluator-optimizer.png)    

- Workflow type: Parallelization
  - Split a subtask into multiple sub-tasks
  - Run the sub tasks in parallel
  - Aggregate the results together
  - The parallelized sub-tasks don't need to be identical - each can have a specialized prompt, set of tools.
  - 


Agents
- claude is given a goal and a set of tools. Claude is expected to figure out how to complete the goal through the provided tools.
