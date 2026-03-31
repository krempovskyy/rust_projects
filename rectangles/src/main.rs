fn main() {
    let rectangle1 = Rectangle {
        width: 30,
        lenght: 50,
    };

    println!("the area is {} square units", area(&rectangle1));
    println!("rectangle1 is the {rectangle1:?}");
}

#[derive(Debug)]
struct Rectangle {
    width: u32,
    lenght: u32,
}

fn area(rectangle: &Rectangle) ->  u32 {
    rectangle.width*rectangle.lenght
}
