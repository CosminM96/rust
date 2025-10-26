fn add(num_one: i32, num_two: i32) -> i32 {
    return num_one + num_two;
}

fn main() {
    let mut total: i32 = add(10, 15);
    let mut free_shipping: bool = false;

    if total > 50 {
        println!("Free shipping!");
        free_shipping = true;
    } else if total > 20 {
        println!("Add more items for free shipping!");
    } else {
        println!("No free shipping");
    }

    total = match free_shipping {
        true => total + 0,
        false => total + 5,
    };

    match total {
        1 => println!("1"),
        2 => println!("2"),
        _ => println!("No match found"),
    }

    println!("Total: {:?}", total);

    let items: [i32; 5] = [1, 2, 3, 4, 5];
    println!("Total: {:?}", items);

    let vector_items: Vec<i32> = vec![1, 2, 3, 4, 5];
    let mut vector_items_2: Vec<i32> = Vec::new();
    vector_items_2.push(1);
    vector_items_2.push(2);
    vector_items_2.push(3);
    vector_items_2.push(4);
    vector_items_2.push(5);
    println!("Total vector1: {:?}", vector_items);
    println!("Total vector2: {:?}", vector_items);
}
