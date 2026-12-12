fn main() {
    let maybe_number = Some(50);

    if let Some(number) = maybe_number {
        println!("The number is: {}", number);
    } else {
        println!("No number found.");
    }

    let any_number: Option<Option<()>> = None;

    if let Some(number) = any_number {
        println!("The number is: {:?}", number);
    } else {
        println!("No number found.");
    }

    let unk_number: Option<Option<()>> = Some(None);

    if let Some(number) = unk_number {
        println!("The number is: {:?}", number);
    } else {
        println!("No number found.");
    }

    let tmp_number: Option<Option<Option<()>>> = Some(Some(None));

    if let Some(Some(number)) =  tmp_number {
        println!("The number is: {:?}", number);
    } else {
        println!("No number found.");
    }

    let test_number = Some(Some(50));

    if let Some(Some(number)) =  test_number {
        println!("The number is: {}", number);
    } else {
        println!("No number found.");
    }

    let un_number: Option<Option<i32>> = Some(Some(50));

    if let Some(Some(number)) =  un_number {
        println!("The number is: {}", number);
    } else if let Some(None) = un_number {
        println!("The number is: None");
    } else {
        println!("No number found.");
    }
}