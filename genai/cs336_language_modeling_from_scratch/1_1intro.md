course URL: https://stanford-cs336.github.io/spring2025/

Youtube course playlist: https://www.youtube.com/watch?v=SQ3fZ1sAqXI&list=PLoROMvodv4rOY23Y0BoGoBGgQ1zmU_MT_&index=1

Lecture 1: https://stanford-cs336.github.io/spring2025-lectures/?trace=var/traces/lecture_01.json

### Papers
DeepSeek - V3 technical report - https://arxiv.org/pdf/2412.19437

![Overview](./overview.png)

- Tokenizers convert between strings and sequences of integers (tokens)
- Byte-Pair Encoding (BPE) Tokenizer
- Architecture: original Transformer
  - Activatin functions
  - Positional encodings
  - Normalization: LayerNorm, RMSNorm
  - Placement of Normalization
  - Attention: full, sliding window, linear
  - State space models: Hyena
- Training
  - Optimizer
  - Learning rate schedule
  - Batch size
  - Regularization
  - Hyperparameters (number of heads, hidden dimension)

Systems
- Squeeze the most out of hardware
- Kernels, Parallelism, inference
- Organize computation to maximize utilization of GPUs by minimizing data movement
- Write kernels in CUDA/Triton/CUTLASS/ThunderKittens
- Parallelism
- Inference: how to use models. Generate tokens given a prompt. 2 phases: prefill and decode

Scaling Laws
- Do experiments at small scale, predict Hyperparameters, loss at large scale
- Given a FLOPs budget(C), use a bigger model(N) or train on more tokens (D)
- Paper: Compute-Optimal scaling laws [Kaplan+2020][Hoffmann+2022]
- D = 20 N (1.4 B parameter model should be trained on 28B tokens)

Data
- What capabilities do we want the model to have?
- Multilingual? Code? Math?
- Evaluation: textbook evaluation for lanauage models
- Data Curation: data does not just fall from the sky
- Data Processing: Transformation, Filtering, Deduplication

Alignment
- A base model is good at completing the next token. Alignment makes the model actually useful.
- Goals of alignment:
  - Get the lanauage model to follow instructions
  - Tune the style (format, length, tone etc)
  - Incorporate safety (eg: refusals to answerr harmful questions)
- 2 phases
  - supervised finetuning (SFT): Instruction data: (prompt, response) pairs
  - learning from feedback:
    - preference data: generate multiple responses using model to a given prompt. User provides preferences.
- Verifiers
  - Formal verifiers (ef: for code, math)
  - Learned verifiers: train against an LM as a judge
- Algorithms
  - PPO - Proximal Policy Optimization from reinforcement learning
  - DPO - Direct Policy Optimization for preference data
  - Group Relative Preference Optimization (GRPO): remove value function
