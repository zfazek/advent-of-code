sort input.txt | uniq -c | sort -n | tail -3 | awk 'BEGIN{p=1} {p*=$2} END{print p}'
sort input.txt | uniq -c | sort -n | head -3 | awk 'BEGIN{p=1} {p*=$2} END{print p}'
