// Once Rust is installed via rustup, updating to a newly released version is easy. From your terminal, run the following update script:
// rustup update

// run cargo init, which will create a new rust project for you.

#[derive(Clone, Copy)]
struct Laptop {
    is_working: bool,
    id: u32,
}

impl Laptop {
    fn get_cond(&self) -> bool {
        return self.is_working;
    }
}

#[derive(Clone)]
struct User {
    is_active: bool,
    id: u32,
    name: String
}

enum Shape {
    Circle(f32),
    Rectangle(f32,f32),
    Square(f32)
}

fn calc_area(shape: Shape) -> f32 {
    match shape {
        Shape::Circle(r) => std::f32::consts::PI*r*r,
        Shape::Square(a) => a*a,
        Shape::Rectangle(l,b ) => l*b
    }
}

fn main() {
    // variables
    let age: i8 = 25;
    println!("{}",i8::MAX);
    println!("{}",u8::MAX);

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
    println!("{}",mut_s2);

    let l1 = Laptop {
        is_working: true,
        id: 32984289
    };
    print_laptop_details(l1);
    l1.get_cond();

    println!("id: {}, is_working: {}",l1.id, l1.is_working);
    // The above line would error out if no copy trait

    let u1: User = User { is_active: true, id: 3892, name: "John Doe".to_string() };
    print_user_details(u1.clone());
    println!("id: {}, name: {}, is_active: {}",u1.id, u1.name, u1.is_active);

    let circle = Shape::Circle(7.0);
    let rect = Shape::Rectangle(2.0, 3.5);
    let sq = Shape::Square(3.0);
    println!("Area of circle is {}", calc_area(circle));
    println!("Area of rectangle is {}", calc_area(rect));
    println!("Area of square is {}", calc_area(sq));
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

fn print_laptop_details(l: Laptop) {
    println!("id: {}, is_working: {}",l.id, l.is_working);
}

fn print_user_details(u: User) {
    println!("id: {}, name: {}, is_active: {}",u.id, u.name, u.is_active);
}