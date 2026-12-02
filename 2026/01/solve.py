from collections import Counter
import math

# Read the input file containing the list of IDs
with open('input.txt', 'r') as f:
    # Parse each non-empty line as an integer
    ids = [int(line.strip()) for line in f if line.strip()]

# Find the 3 most common IDs (most_common returns tuples of (id, count))
most_common_tuples = Counter(ids).most_common(3)

# Extract just the ID values
top_three_ids = [item[0] for item in most_common_tuples]

# Multiply the three IDs together
result = math.prod(top_three_ids)

print(f"The three most common IDs are: {top_three_ids}")
print(f"Their product is: {result}")
