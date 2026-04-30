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
    let mut orfs = Vec::new();
    for frame in 0..3 {
        let mut i = frame;
        while i + 3 <= seq.len() {
            let codon = &seq[i..i + 3];
            if codon == "ATG" {
                let mut j = i;
                let mut current_orf = String::new();
                while j + 3 <= seq.len() {
                    let next_codon = &seq[j..j + 3];
                    current_orf.push_str(next_codon);
                    if next_codon == "TAA" || next_codon == "TAG" || next_codon == "TGA" {
                        orfs.push(current_orf.clone());
                        break;
                    }
                    j += 3;
                }
                i = j;
            }
            i += 3;
        }
    }
    orfs
}
fn main() {
    let dna = "ATGGCCATTGTAATGGGCCGCTGAAAGGGTGCCCGATAG";
    println!("DNA length: {}", dna.len());
    let orfs = find_orfs(dna);
    println!("Found ORFs:");
    for (i, orf) in orfs.iter().enumerate() {
        println!("ORF {}: {}", i + 1, orf);
        let protein = translate(orf);
        println!("Protein {}: {}", i + 1, protein);
    }
}