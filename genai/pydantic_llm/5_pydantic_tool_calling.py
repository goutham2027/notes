import json
import os
from datetime import date

from dotenv import load_dotenv
from mistralai.client import Mistral
from pydantic import BaseModel, ValidationError, EmailStr, Field, field_validator
from pydantic_ai import Agent
from typing import Optional, List, Literal
import nest_asyncio

load_dotenv()
model = 'mistral:mistral-large-latest'


class UserInput(BaseModel):
    name: str
    email: EmailStr
    query: str
    order_id: Optional[str] = Field(
        None,  # default value
        description="Order ID if available (format: ABC-12345)"
    )
    purchase_date: Optional[date] = None

    @field_validator("order_id")
    def validate_order_id(cls, order_id):
        import re
        if order_id is None:
            return order_id
        pattern = r"^[A-Z]{3}-\d{5}$"
        if not re.match(pattern, order_id):
            raise ValueError(
                "order_id mus be in format ABC-12345"
            )
        return order_id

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

# faq lookup tool input
class FAQLookupArgs(BaseModel):
    query: str = Field(..., description="User's query")
    tags: List[str] = Field(..., description="Relevant keyword tags from the customer query")


# check order status tool input
class CheckOrderStatusArgs(BaseModel):
    order_id: str = Field(
        ..., description="Customer's order ID (format: ABC-12345)"
    )
    email: EmailStr = Field(..., description="Customer's email address")

    @field_validator("order_id")
    def validate_order_id(cls, order_id):
        import re
        if order_id is None:
            return order_id
        pattern = r"^[A-Z]{3}-\d{5}$"
        if not re.match(pattern, order_id):
            raise ValueError(
                "order_id mus be in format ABC-12345"
            )
        return order_id


def validate_user_input(user_json: str):
    try:
        user_input = UserInput.model_validate_json(user_json)
        print("User input validated")
        return user_input
    except ValidationError as e:
        print(f"unexpected error {e}")
        return None

def create_customer_query(valid_user_json: str) -> CustomerQuery:
    customer_query_agent = Agent(
        model=model,
        output_type=CustomerQuery,
    )
    response = customer_query_agent.run_sync(valid_user_json)
    print("Customer query generated")
    return response.output

faq_db = [
    {
        "question": "How can I reset my password?",
        "answer": "To reset your password, click 'Forgot Password' on the sign-in page and follow the instructions sent to your email.",
        "keywords": ["password", "reset", "account"]
    },
    {
        "question": "How long does shipping take?",
        "answer": "Standard shipping takes 3-5 business days. You can track your order in your account dashboard.",
        "keywords": ["shipping", "delivery", "order", "tracking"]
    },
    {
        "question": "How can I return an item?",
        "answer": "You can return any item within 30 days of purchase. Visit our returns page to start the process.",
        "keywords": ["return", "refund", "exchange"]
    },
    {
        "question": "How can I delete my account?",
        "answer": "To delete your account, go to your account settings tab and select 'delete account'.",
        "keywords": ["delete", "account", "remove"]
    }
]

# Create a fake order database
order_db = {
    "ABC-12345": {
        "status": "shipped", "estimated_delivery": "2025-12-05",
        "purchase_date": "2025-12-01", "email": "joe@example.com"
    },
    "XYZ-23456": {
        "status": "processing", "estimated_delivery": "2025-12-15",
        "purchase_date": "2025-12-10", "email": "sue@example.com"
    },
    "QWE-34567": {
        "status": "delivered", "estimated_delivery": "2025-12-20",
        "purchase_date": "2025-12-18", "email": "bob@example.com"
    }
}

def lookup_faq_answer(args: FAQLookupArgs) -> str:
    """
    Look up an FAQ answer by matching tags and words in query
    to FAQ entry keywords
    """
    query_words = set(word.lower() for word in args.query.split())
    tag_set = set(tag.lower() for tag in args.tags)
    best_match = None
    best_score = 0
    for faq in faq_db:
        keywords = set(k.lower() for k in faq["keywords"])
        score = len(keywords & tag_set) + len(keywords & )

# user_input_json = '''
# {
#     "name": "Joe",
#     "email": "joe@example.com",
#     "query": "I ordered a new computer monitor and it arrived with the screen broken",
#     "order_id": "ABC-12345",
#     "purchase_date": "2025-12-31"
# }
# '''

# valid_data = validate_user_input(user_input_json).model_dump_json()
# customer_query = create_customer_query(valid_data)
# print(type(customer_query))
# print(customer_query.model_dump_json(indent=2))
