https://learn.deeplearning.ai/courses/pydantic-for-llm-workflows/

pydantic - data validation package

- With Pydantic we mention the data model and data type we expect.
- Two ways of doing
1. Prompt -> llm -> json output -> valid_data = CustomerQuery.model_validate_json(JSON output)
2. prompt + pydantic model -> LLM
- Another Use case for pydantic in llm flows in tool calling

pydantic usecases in llm workflows
1. structured responses
2. tool calling
