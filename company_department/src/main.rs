use std::io;
use std::collections::HashMap;

fn main() {
    let mut company: HashMap<String, Vec<String>> = HashMap::new();

    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        let words: Vec<&str> = input.split_whitespace().collect();
        
        if words.is_empty() {
            continue;
        } else if words[0] == "quit" {
            break;
        } else if words[0] == "Add" {
            let name = words[1].to_string();
            let department = words[3].to_string();
            company.entry(department).or_insert(Vec::new()).push(name);
            println!("added {} to {}", words[1], words[3]);
        } else if words[0] == "list" {
            if words[1] == "all" {
                for (department, employees) in &company {
                    let mut sorted = employees.clone();
                    sorted.sort();
                    println!("Department: {}", department);
                    for emp in &sorted {
                        println!("  - {}", emp);
                    }
                }
            } else {
                let department = words[1];
                match company.get(department) {
                    Some(employees) => {
                        let mut sorted = employees.clone();
                        sorted.sort();
                        for emp in &sorted {
                            println!("  - {}", emp);
                        }
                    }
                    None => println!("department not found"),
                }
            }
        } else {
            println!("unknown command")
        }
    }
        
}


