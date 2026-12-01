# passing a pydantic model in api call
import json
import os
from datetime import date

from dotenv import load_dotenv
from mistralai.client import Mistral
from pydantic import BaseModel, ValidationError, EmailStr, Field
from pydantic_ai import Agent
from typing import Optional, List, Literal
import nest_asyncio


nest_asyncio.apply()
load_dotenv()


class UserInput(BaseModel):
    name: str
    email: EmailStr
    query: str
    order_id: Optional[int] = Field(
        None,  # default value
        description="5-digit order number (cannot start with 0)",
        ge=10000,
        le=99999
    )
    purchase_date: Optional[date] = None

# inherits from UserInput
class CustomerQuery(UserInput):
    priority: str = Field(
        ..., description="Priority level: low, medium, high"
    )
    category: Literal[
        'refund_request', 'information_request', 'other'
    ] = Field(..., description="Query category")
    is_complaint: bool = Field(
        ..., description="Whether this is a complaint"
    )
    tags: List[str] = Field(..., description="Relevant keyword tags")


user_input_json = '''
{
    "name": "Joe",
    "email": "joe@example.com",
    "query": "I ordered a new computer monitor and it arrived with the screen broken",
    "order_id": 12345,
    "purchase_date": "2025-12-31"
}
'''
user_input = UserInput.model_validate_json(user_input_json)
prompt = (
    f"Analyze the following customer query {user_input}"
    f"and provide a structured response"
)

from pydantic_ai.models.mistral import MistralModel
from pydantic_ai.providers.mistral import MistralProvider
# model = MistralModel(
#     'mistral-large-latest', provider=MistralProvider(api_key=os.environ["MISTRAL_API_KEY"], base_url="https://api.mistral.ai/v1/")
# )
# model = "mistral-large-latest"

agent = Agent(
    'mistral:mistral-large-latest',
    output_type=CustomerQuery
)
response = agent.run_sync(prompt)

print(response)
