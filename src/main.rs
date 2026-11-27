mod tools;
use tools::{Ipv4, Ipv4Tools};

fn main() {
    println!("Network tools is starting...\n");
    let tools = Ipv4Tools::new();


    let decimal_ip = tools.string_to_decimal("255.255.255.255");
    let cidr = 32;

    let ipv4 = Ipv4::new(decimal_ip, cidr);

    println!("{}\n", ipv4);

    println!("Binary representation: {:?}", ipv4.binary_format());
    println!("Binary representation: {:?}", ipv4.string_format());
    println!("Binary representation: {:?}", ipv4.string_format());

    println!("\nNetwork tools has finished.");
}
