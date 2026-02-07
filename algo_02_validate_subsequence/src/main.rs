
fn main() {
    println!("Validate Subsequence !");
    let sequence = [5, 1, 22, 25, 6, -1, 8, 10, 3 ];
    let sub_sequence = [1, 6, -1, 10];

    if validate_subsequence(&sequence, &sub_sequence) {
        println!("Subsequence exist !");
    } else {
        println!("Not Found !");
    }

    if validate_subsequence_iteration(&sequence, &sub_sequence) {
        println!("Iteration Subsequence exist !");
    } else {
        println!("Iteration Not Found !");
    }
}

fn validate_subsequence(sequence: &[i32], sub_sequence: &[i32]) -> bool {

    let mut idx = 0;
    let mut found = false;

    for &sub_value in sub_sequence {

        found = false;

        for i in idx..sequence.len() {

            if sub_value == sequence[i] {
                found = true;
                idx = i + 1;
                println!("index {} : {}", i, sub_value);
                break;
            }

        }

        if !found { break; }

    }

    found

}


fn validate_subsequence_iteration(sequence: &[i32], sub_sequence: &[i32]) -> bool {
    let mut iter = sequence.iter();

    for &sub in sub_sequence {
        if iter.find(|&&x| x == sub).is_none() {
            return false;
        }
    }

    true
}