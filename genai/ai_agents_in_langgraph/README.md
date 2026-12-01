https://learn.deeplearning.ai/courses/ai-agents-in-langgraph/

ReAct (Reason + Act) Pattern
https://til.simonwillison.net/llms/python-react-pattern

LangGraph components

LangChain Components
-> Prompt templates allow reusable prompts
-> Tools

-> LangGraph helps to orchestrate
- Cyclic graphs
- persistence
- Human in the loop

-> LangGraph is an extension of LangChain that supports graphs
-> Single and Multi-agent flows are described and represented as graphs


Nodes: Agents or functions
Edges: connect nodes
Conditional edges: decisions

- Agent state is accessible to all parts of the graph
- It is local to the graph
- Can be stored in a persistence layer
