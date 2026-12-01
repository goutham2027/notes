import os

from openai import OpenAI

from dotenv import load_dotenv, find_dotenv
from langchain.chat_models import ChatOpenAI

_ = load_dotenv(find_dotenv())  # read local .env file

# openai.api_key = os.getenv("OPENAI_API_KEY")

client = OpenAI()


def get_completion(
    prompt,
    # model="gpt-4o-mini",
    model="gpt-3.5-turbo",
):
    messages = [{"role": "user", "content": prompt}]
    response = client.chat.completions.create(
        model=model,
        messages=messages,
        temperature=0,  # this is the degree of randomness of the model's output
    )
    return response.choices[0].message
