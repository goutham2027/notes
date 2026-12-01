import os

from dotenv import load_dotenv, find_dotenv
from mistralai.client import Mistral

from tools import calculate, average_dog_weight, known_actions

_ = load_dotenv(find_dotenv()) # read local .env file

from langgraph.graph import StateGraph, END
from typing import TypedDict, Annotated
import operator
from langchain_core.messages import AnyMessage, SystemMessage, HumanMessage, ToolMessage
from langchain_mistralai import ChatMistralAI
from langchain_community.tools.tavily_search import TavilySearchResults


tool = TavilySearchResults(max_results=4)
print(type(tool))
print(tool.name)

api_key = os.environ["MISTRAL_API_KEY"]
model = "mistral-large-4"

# client = Mistral(api_key=api_key)


class AgentState(TypedDict):
    messages: Annotated[list[AnyMessage], operator.add]


class Agent:

    def __init__(self, model, tools, system=""):
        self.system = system
        graph = StateGraph(AgentState)

        graph.add_node("llm", ...)
        graph.add_node("action", ...)

        graph.add_conditional_edges(
            "llm",
            ...,
            {True: "action", False: END}
        )

        # first arg: start of the edge
        # second arg: end of the edge
        graph.add_edge("action", "llm")

        graph.set_entry_point("llm")
        self.graph = graph.compile()
        self.tools = {t.name: t for t in tools}
        self.model = model.bind_tools(tools)

    def call_mistral(self, state: AgentState):
        messages = state['messages']
        if self.system:
            messages = [SystemMessage(content=self.system)] + messages
        message = self.model_invoke(messages)
        return {'messages': [message]}
