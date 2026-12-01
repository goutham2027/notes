# Tokenization
Andrej Karpathy's video on Tokenization -
https://www.youtube.com/watch?v=zduSFxRajkE

- Raw text is generally represented as Unicode strings
- Converting these strings to integers
- Language model places a probability distribution over sequences of tokens
string = "hello world"
indices = [15496, 11, 995, 0]
each integer represents a Tokenization

Tokenizer is a class that implements the encode and decode methods. The vocabulary size is number of possible tokens (integers)

Character based tokenizer
Byte based tokenizer
Word based tokenizer
Byte Pair Encoding (BPE)

### Byte Pair Encoding (BPE)
- Introduced by Philip Gage in 1994 for data compression
- It was adapted to NLP for neural machine translation (Sennrich+ 2015)
- BPE was used by GPT-2
- Basic idea of BPE
  - Train the tokenizer on raw text to automatically determine the vocabulary
  - Common sequences of characters are represented by a single token, rare sequences are represented by many tokens
- GPT2 paper used word based tokenization to break up the text into initial segments and run the original BPE algorithm on each segment
- Start with each byte as a token, and successfully merge the most common pair of adjacent tokens.
