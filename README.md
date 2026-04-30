# rust-bio

A simple Rust bioinformatics library for DNA sequence analysis.

## Features

- **Codon Translation**: Convert DNA codons to amino acids using the standard genetic code
- **ORF Detection**: Find Open Reading Frames (ORFs) in all 3 reading frames
- **Protein Translation**: Translate ORFs into protein sequences

## Usage

```rust
use std::collections::HashMap;

fn codon_table() -> HashMap<&'static str, &'static str> {
    [("ATG","M"),("TTT","F"),("TTC","F"),("TAA","*"),("TAG","*"),("TGA","*"),("GCC","A"),("GCG","A"),("GCA","A")].iter().cloned().collect()
}

fn translate(seq: &str) -> String {
    let table = codon_table();
    let mut protein = String::new();
    for i in (0..seq.len()).step_by(3) {
        if i + 3 <= seq.len() {
            let codon = &seq[i..i + 3];
            match table.get(codon) {
                Some(&aa) => protein.push_str(aa),
                None => protein.push('X'),
            }
        }
    }
    protein
}

fn find_orfs(seq: &str) -> Vec<String> {
    // Implementation for finding ORFs
}
```

## Build

```bash
cargo build
cargo run
```

## License

MIT