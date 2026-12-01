from llama_index.core import SimpleDirectoryReader
from llama_index.core import VectorStoreIndex
from llama_index.core import Document
from llama_index.embeddings.huggingface import HuggingFaceEmbedding
from llama_index.embeddings.openai import OpenAIEmbedding
from llama_index.core.node_parser import SentenceSplitter
from llama_index.core.ingestion import IngestionPipeline
from llama_index.vector_stores.chroma import ChromaVectorStore
from llama_index.llms.anthropic import Anthropic
from llama_index.core.evaluation import FaithfulnessEvaluator

import asyncio
import chromadb
import os

db = chromadb.PersistentClient(path="./python_files_chroma_db")
chroma_collection = db.get_or_create_collection("pyfiles")
vector_store = ChromaVectorStore(chroma_collection=chroma_collection)
reader = SimpleDirectoryReader(input_dir="files")
documents = reader.load_data()

haiku_model3 = "claude-3-haiku-20240307"
sonnet_model3_5 = "claude-3-5-sonnet-20240620"
use_model = haiku_model3

model = Anthropic(
    model=use_model,
    api_key=os.environ["ANTHROPIC_API_KEY"],
)


embedding = OpenAIEmbedding(model="text-embedding-3-small")

pipeline = IngestionPipeline(
    transformations=[SentenceSplitter(chunk_overlap=0), embedding],
    vector_store=vector_store,
)


async def process_documents():
    nodes = await pipeline.arun(documents=documents)
    index = VectorStoreIndex.from_vector_store(vector_store, embed_model=embedding)
    return index


if __name__ == "__main__":
    index = asyncio.run(process_documents())

    # querying
    query_engine = index.as_query_engine(llm=model, response_mode="tree_summarize")
    evaluator = FaithfulnessEvaluator(llm=model)

    response = query_engine.query("How to get images from a website?")

    eval_result = evaluator.evaluate_response(response=response)
    print(eval_result.passing)
