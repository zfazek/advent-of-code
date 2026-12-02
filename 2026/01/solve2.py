from collections import Counter
import math

# Read the input file containing the list of IDs
with open('input.txt', 'r') as f:
    # Parse each non-empty line as an integer
    ids = [int(line.strip()) for line in f if line.strip()]

# Count the frequency of each ID
counts = Counter(ids)

# most_common() with a negative index or sorted items gets the least common elements.
# Alternatively, sorted(counts.items(), key=lambda x: x[1]) gets them from lowest frequency to highest.
sorted_by_frequency = sorted(counts.items(), key=lambda x: (x[1], x[0]))

# Extract the 3 least common IDs
bottom_three_tuples = sorted_by_frequency[:3]
bottom_three_ids = [item[0] for item in bottom_three_tuples]

# Multiply the three least common IDs together
result = math.prod(bottom_three_ids)

print(f"The three least common IDs are: {bottom_three_ids}")
print(f"Their product is: {result}")
