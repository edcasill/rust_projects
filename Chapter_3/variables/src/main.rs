fn main() {
    //mutability. change the variable value
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");

    //shadowing. creates a new variable with the same name, and sometimes the value, inmutable
    let y = 5;
    let y = y + 1;
    {
        let y = y * 2;
        println!("The value of y in the inner scope is: {y}");
    }
    println!("The value of y is: {y}");

    //the following give us te qty of spaces
    //transform the string into number
    let spaces = "    ";
    let spaces = spaces.len();
    println!("The spaces in spaces are: {spaces}");
}
