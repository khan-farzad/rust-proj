// Once Rust is installed via rustup, updating to a newly released version is easy. From your terminal, run the following update script:
// rustup update

// run cargo init, which will create a new rust project for you.

fn main() {
    // variables
    let age: i8 = 25;

    // Overflow
    // i8::MAX = 127
    // let mut x: i8 = 23;
    // x += 127; 

    let is_male: bool = true;
    if is_male {
        print!("Hi, I am male. ");
    }
    else {
        println!("Hi, I am female.");
    }

    let name: String = String:: from("Farzad Khan");
    println!("My full name is {}", name);

    let is_voter = is_voter(age);
    let first_name: String = get_first_name(name);
    if is_voter {
        println!("{} is eligible to vote in India.", first_name);
    }
    else {
        println!("{} is not eligible to vote in India", first_name);
    }
}

fn is_voter(age:i8) -> bool {
    return age >= 18;
}

pub fn get_first_name(str: String) -> String {
    let mut s:String = String::from("");
    for ch in str.chars() {
        if ch == ' ' {
            break;
        }
        else {
            s.push(ch);
        }
    }
    return s;
}