use std::collections::HashSet;

fn main() {
    let target_sum = 10;
    let arrays = vec![3, 5, -4, 8, 11, 1, -1, 6];
    if let Some((x, y)) = two_sum_simple(&arrays, target_sum) {
        println!("Le couple simple search est ({}, {})", x, y);
    }

    let target_sum = 10;
    let arrays = vec![3, 5, -4, 8, 11, 1, -1, 6];
    if let Some((x, y)) = two_sum_hash(&arrays, target_sum) {
        println!("Le couple hash search est ({}, {})", x, y);
    }

    let target = 13;
    let arrays = vec![-4, -1, -1, 3, 5, 6, 8, 11];
    if let Some((x, y)) = two_sum_sorted(&arrays, target) {
        println!("Le couple sorted search est ({}, {})", x, y);
    }
}

/**
 * O(n^2)
 */
fn two_sum_simple(arr: &[i32], target: i32) -> Option<(i32, i32)> {

    for (i, &x) in arr.iter().enumerate() {
        for &y in &arr[i + 1..] {
            if x + y == target {
                return Some((x, y));
            }
        }
    }

    None
}

/**
 * Utilisation d'une table de hachage
 * x + y = 10 -> y = 10 - x
 * On vérifie si le résultat est dans le tableau
 * On stocke x à chaque fois dans la table de hashage
 * O(n)
 */
fn two_sum_hash(arr: &[i32], target: i32) -> Option<(i32, i32)> {

    let mut seen = HashSet::new();

    for &x in arr {
        let y = target - x;

        if seen.contains(&y) {
           return Some((x, y));
        }

        seen.insert(x);
    }

    None
}

/**
 * On effectue un tri, 
 * On positionne deux pointeurs, au debut et à la fin
 * On additionne les valeurs pointées
 * O(nlog(n))
 */
fn two_sum_sorted(arr: &[i32], target: i32) -> Option<(i32, i32)> {

    let mut v = arr.to_vec();
    v.sort();

    let (mut i, mut j) = (0, v.len().wrapping_sub(1));

    while i < j {

        match v[i] + v[j] {
            s if s > target => j -= 1,
            s if s < target => i += 1,
            _ => return Some((v[i], v[j]))
        }

    }

    None
}