### MCP - Model Context Protocol

3 server primitives
1. Tools: model controlled - claude decides when to call these. Results are used by Claude
  - Giving additional functionality to Claude
2. Resources: app controlled - app decides when to call these. Results are primarily used by the app.
  - Getting data into the app
  - Adding context to messages
3. Prompts: user controlled. User decides when to use these. Workflows to run based on user input, like a slash command, button click, or menu option

- Shifts the burden of tool definitions and execution onto MCP servers

Who authors the MCP servers?
Anyone. Often the service provider itself will make their own MCP implementation. We can make a MCP server to wrap up access to some service

How is using an MCP server different from just calling a service's API directly?
MCP servers provide tool schemas + functions. If we want to directly call an API directly, we need to write these on our own.

Are MCP servers and tools use the same thing?
MCP servers provide tool schema + functions already defined for you. Who is doing the actual work?


#### MCP Clients
MCP client provides communication between your server and a MCP server

MCP is transport agnostic
Communication b/w the client and server can be done over many protocols.

MCP specification defines different types of messages that can be exchanged.
ListToolsRequest: MCP Client -> MCP Server (for Github)
  - Give me a list of tools you provide
ListToolsResponse: MCP Server (for Github) -> MCP Client
  - Here are the tools I can run

CallToolRequest: MCP Client -> MCP Server (for Github)
  - Please run a particular tool with these arguments
CallToResult: MCP Server (for Github) -> MCP Client
  - Here's the result of the tool run

Sequence flow
![MCP Sequence](./mcp_sequence.png)

#### CLI based chatbot
![MCP flow](./mcp_project.png)

MCP SDK
- The MCP project provides SDKs for building servers and clients in a variety of languages
```python
from mcp.server.fastmcp import fastmcp

mcp = FastMCP("DocumentMCP", log_level="ERROR")

```

```bash
# the following  command starts a debugging session in the browser
mcp dev mcp_server.py
```

#### Resources
- Resoruces in MCP servers allows us to expose data to clients, similar to GET request handlers in a typical HTTP server.
- Perfect for scenarios where we need to fetch information rather than perform actions.
- Can return any type of data - strings, JSON, binary
- 2 types of resources: direct resource and templated resource
- Direct resource: URI doesn't contain any params
- Templated Resource: URI contains one or more params


![MCP resources flow](./mcp_resources_flow.png)

#### Prompts
- Defines a set of User and Assistant messages that can be used by the client
- These prompts should be high quality, well-tested and relevant to the overall purpose of the MCP
