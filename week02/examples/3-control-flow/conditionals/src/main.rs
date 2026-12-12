fn main() {
    let proceed = true;

    if proceed {
        println!("Proceeding with the operation.");
    } else {
        println!("Operation aborted.");
    }

    let weight = 140.0;
    if weight > 150.0 {
        println!("You are overweight.");
    } else if weight < 100.0 {
        println!("You are underweight.");
    } else {
        println!("You have a healthy weight.");
    }
}