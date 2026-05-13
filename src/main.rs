use std::io;

#[derive(Debug)]
struct Bill {
    name: String,
    amount: f64,
}

fn main() {
    let mut bills: Vec<Bill> = Vec::new();

    loop {
        println!("\n==== BILL MANAGER ====");
        println!("1. Add Bill");
        println!("2. View Bills");
        println!("3. Remove Bill");
        println!("4. Edit Bill");
        println!("5. Exit");

        let mut choice = String::new();

        println!("Enter your choice:");
        io::stdin().read_line(&mut choice).unwrap();

        match choice.trim() {
            "1" => add_bill(&mut bills),
            "2" => view_bills(&bills),
            "3" => remove_bill(&mut bills),
            "4" => edit_bill(&mut bills),
            "5" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice"),
        }
    }
}

fn add_bill(bills: &mut Vec<Bill>) {
    let mut name = String::new();
    let mut amount = String::new();

    println!("Enter bill name:");
    io::stdin().read_line(&mut name).unwrap();

    println!("Enter bill amount:");
    io::stdin().read_line(&mut amount).unwrap();

    let bill = Bill {
        name: name.trim().to_string(),
        amount: amount.trim().parse().unwrap_or(0.0),
    };

    bills.push(bill);

    println!("Bill added successfully!");
}

fn view_bills(bills: &Vec<Bill>) {
    println!("\n==== YOUR BILLS ====");

    if bills.is_empty() {
        println!("No bills found.");
    } else {
        for (i, bill) in bills.iter().enumerate() {
            println!("{}. {} - ${}", i + 1, bill.name, bill.amount);
        }
    }
}

fn remove_bill(bills: &mut Vec<Bill>) {
    view_bills(bills);

    let mut input = String::new();

    println!("Enter bill number to remove:");
    io::stdin().read_line(&mut input).unwrap();

    let index: usize = input.trim().parse().unwrap_or(0);

    if index > 0 && index <= bills.len() {
        bills.remove(index - 1);
        println!("Bill removed successfully!");
    } else {
        println!("Invalid number.");
    }
}

fn edit_bill(bills: &mut Vec<Bill>) {
    view_bills(bills);

    let mut input = String::new();

    println!("Enter bill number to edit (0 to cancel):");
    io::stdin().read_line(&mut input).unwrap();

    let index: usize = input.trim().parse().unwrap_or(0);

    if index == 0 {
        println!("Edit cancelled.");
        return;
    }

    if index > 0 && index <= bills.len() {
        let mut new_name = String::new();
        let mut new_amount = String::new();

        println!("Enter new bill name:");
        io::stdin().read_line(&mut new_name).unwrap();

        println!("Enter new amount:");
        io::stdin().read_line(&mut new_amount).unwrap();

        bills[index - 1].name = new_name.trim().to_string();
        bills[index - 1].amount =
            new_amount.trim().parse().unwrap_or(0.0);

        println!("Bill updated successfully!");
    } else {
        println!("Invalid number.");
    }
}