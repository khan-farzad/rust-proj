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

    // OWNERSHIP - ONLY one owner at a time
    let s1: String = String::from("Hello World!");

    // The below two lines would cause a compile error because ownership has been moved.
    // let s2: String = s1;
    // println!("{}", s1);
    // FIX
    // let s2: String = s1.clone();
    
    // print_fn(s1);
    // ownership moved to str
    // println!("{}", s1);
    // FIX
    // print_fn must return the string back to s2.

    // RULES FOR REFERENCES
    // multiple immutable references
    // OR
    // only ONE mutable references

    let s2 = &s1;
    println!("{}",s2);

    print_fn(&s1);


    let mut mut_s1 = String::from("City : ");
    mut_s1 = update_city(mut_s1);
    println!("{}", mut_s1);
    // Alternative
    let mut mut_s2 = String::from("City : ");
    update_city_ref(&mut mut_s2);
    println!("{}",mut_s2)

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

fn print_fn(str: &String) {
    println!("{}", str);
}

fn update_city(mut form: String) -> String {
    form.push_str("Gurugram");
    return form;
}

fn update_city_ref(form: &mut String) {
    form.push_str("Gurugram");
}