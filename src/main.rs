mod tools;
use tools::{Ipv4, Ipv4Tools};

fn main() {
    println!("Network tools is starting...\n");
    let tools = Ipv4Tools::new();


    let decimal_ip = tools.string_to_decimal("192.168.96.64");
    let cidr = 30;

    let ipv4 = Ipv4::new(decimal_ip, cidr);

    println!("{}\n", ipv4);

    println!("Binary representation: {:?}", ipv4.binary_format());
    println!("Binary representation: {:?}", ipv4.string_format());
    println!("Binary representation: {:?}", ipv4.string_format());

    println!("\nNetwork tools has finished.");
}
