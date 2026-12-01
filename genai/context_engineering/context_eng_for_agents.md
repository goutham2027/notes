https://www.youtube.com/watch?v=IS_y40zY-hc

Context Engineering is about how to get more out of the models.

Types of using coding agents
1. work until you run out of context
2. slightly smarter: refresh context - when agent is off track
3. Slightly smarter: intentional compaction. Writing the progress to use it in the new context.
  - What exactly are we compacting?
4. Inline compaction: sub agents
  - Subagents are not playing house
  - Subagents are for context control
5. Frequent intentional compaction
  - Building your entire workflow around context management
  
Why do we need care about context?
- LLMs are pure functions. Tokens in -> Tokens out
- Everything that makes agents good is context engineering.
  - RAG
  - Prompt Engineering
  - State/History
  - Memory
  - Structured outputs
  
Optimize context window for:
  - Correctness
  - Completeness
  - Size
  - Trajectory
  
Context Problems
  - Incorrect information
  - Missing information
  - Too much noise

Keep context utilization less than 40%
3 phases 
- Research
  - Understand how the system works
  - Find all relevant files
  - Explore causes of xyz bug
- Plan
  - Outline the exact implementation steps
  - Include filenames, lines and snippets
  - Explicit about testing steps
- Implement
  - Go write the code

Why do we need code review?

Less important 
 style
 find bugs
 correct solution
 mental alignment
Most important

![Research, Plan, Code](research-plan-code.png)
