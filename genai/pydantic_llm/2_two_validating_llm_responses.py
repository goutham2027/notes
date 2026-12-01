import json
import os
from datetime import date

from dotenv import load_dotenv
from mistralai.client import Mistral
from pydantic import BaseModel, ValidationError, EmailStr, Field
from typing import Optional, List, Literal


load_dotenv()

client = Mistral(api_key=os.environ["MISTRAL_API_KEY"])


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

user_input_json = '''
{
    "name": "Joe",
    "email": "joe@example.com",
    "query": "I forgot my password",
    "order_id": null,
    "purchase_date": null
}
'''

user_input = UserInput.model_validate_json(user_input_json)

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

example_response_structure = f"""{{
    name="Example User",
    email="user@example.com",
    query="I ordered a new computer monitor and it arrived with the screen damaged",
    order_id=12345,
    purchase_date="2025-12-31",
    priority="medium",
    category="refund_request",
    is_complaint=True,
    tags=["monitor", "support", "exchange"]
}}"""


prompt = f"""
Please analyze this user query \n {user_input.model_dump_json(indent=2)}:

Return your analysis as a JSON object matching this exact structure and data types:
{example_response_structure}

Respond ONLY with valid JSON. Do not include any explanations or other text or
formatting before or after the JSON object.
"""
# print(prompt)
# model = "mistral-large-latest"
model = "mistral-medium-2508"
def call_llm(prompt, model="mistral-large-latest"):
    response = client.chat.complete(
        model=model,
        messages=[{"role": "user", "content": prompt}]
    )
    return response.choices[0].message.content

def validate_with_model(data_model, llm_response):
    try:
        validated_data = data_model.model_validate_json(llm_response)
        print("data validation successful")
        print(validated_data.model_dump_json(indent=2))
        return validated_data, None
    except ValidationError as e:
        print(f"error validating data: {e}")
        error_message = (
            f"This response generated a validation error: {e}"
        )
        return None, error_message

response_content = call_llm(prompt)
# print(response_content)
valid_data, error_message = validate_with_model(CustomerQuery, response_content)

def create_retry_prompt(
    original_prompt, original_response, error_message
):
    retry_prompt = f"""
    This is a request to fix an error in the structure of an llm response. Here is the original request:
    <original_prompt>
    {original_prompt}
    </original_prompt>

    Here is the original llm response
    <llm_response>
    {original_response}
    </llm_response>

    This response generated an error:
    <error_message>
    {error_message}
    </error_message>

    Compare the error message and the llm_response and identify what needs to be fixed or removed
    in the llm_response to resolve this error.

    IMPORTANT:
    Respond only with valid JSON. Do not include any explanations or other text or formatting before or after the JSON string.
    Do not wrap the output in between ```json ```
    """

    return retry_prompt

validation_retry_prompt = create_retry_prompt(
    original_prompt=prompt,
    original_response=response_content,
    error_message=error_message
)

# print(validation_retry_prompt)
# exit(0)

retry_response = call_llm(validation_retry_prompt, model)
# print(retry_response)
valid_data, error_message = validate_with_model(CustomerQuery, retry_response)

if error_message is not None:
    second_retry_prompt = create_retry_prompt(
        original_prompt=validation_retry_prompt,
        original_response=retry_response,
        error_message=error_message
    )

    second_retry_response = call_llm(second_retry_prompt, model)

    valid_data, error_message = validate_with_model(CustomerQuery, retry_response)

    if error_message is not None:
        print(second_retry_response)

# data_model_schema = json.dumps(
 # CustomerQuery.model_json_schema(), indent=2
# )
