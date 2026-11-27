use std::fmt;
use crate::tools::{ipv4_tools::Ipv4Tools};

pub struct Ipv4 {
    decimal_format: [u8; 4],
    cidr: u8,
}

impl Ipv4 {
    pub fn new(decimal_format: [u8; 4], cidr: u8) -> Self {
        let _tools = Ipv4Tools::new();
        if ! _tools.is_decimal_valid(&decimal_format) { panic!("Invalid IP address {:?}", decimal_format) }
        if ! _tools.is_cidr_valid(cidr) { panic!("Invalid CIDR value {:?}", cidr) }
        Self {
            decimal_format,
            cidr
        }
    }

    pub fn cidr(&self) -> u8 {
        self.cidr
    }

    pub fn max_users(&self) -> u64 {
        let tools = Ipv4Tools::new();
        tools.get_max_users(self.cidr())
    }

    pub fn subnet_mask_decimal_format(&self) -> [u8; 4] {
        let tools = Ipv4Tools::new();
        tools.cidr_to_subnet_mask(self.cidr())
    }

    pub fn subnet_mask_string_format(&self) -> String {
        let tools = Ipv4Tools::new();
        tools.decimal_to_string(&self.subnet_mask_decimal_format())
    }

    pub fn decimal_format(&self) -> [u8; 4] {
        self.decimal_format.clone()
    }

    pub fn string_format(&self) -> String {
        let tools = Ipv4Tools::new();
        tools.decimal_to_string(&self.decimal_format)
    }

    pub fn binary_format(&self) -> String {
        let tools = Ipv4Tools::new();
        tools.decimal_to_binary(&self.decimal_format)
    }

    pub fn network_address_decimal_format(&self) -> [u8; 4] {
        let tools = Ipv4Tools::new();
        tools.get_network_address(&self.decimal_format(), &self.subnet_mask_decimal_format())
    }

    pub fn network_address_string_format(&self) -> String {
        let tools = Ipv4Tools::new();
        tools.decimal_to_string(&self.network_address_decimal_format())
    }

    pub fn first_host_address_decimal_format(&self) -> [u8; 4] {
        let tools = Ipv4Tools::new();
        tools.get_first_host_address(&self.network_address_decimal_format(), self.cidr())
    }

    pub fn _first_host_address_binary_format(&self) -> String {
        let tools = Ipv4Tools::new();
        tools.decimal_to_binary(&self.first_host_address_decimal_format())
    }

    pub fn first_host_address_string_format(&self) -> String {
        let tools = Ipv4Tools::new();
        tools.decimal_to_string(&self.first_host_address_decimal_format())
    }

    pub fn broadcast_address_decimal_format(&self) -> [u8; 4] {
        let tools = Ipv4Tools::new();
        tools.get_broadcast_address(&self.network_address_decimal_format(), self.cidr())
    }

    pub fn broadcast_address_string_format(&self) -> String {
        let tools = Ipv4Tools::new();
        tools.decimal_to_string(&self.broadcast_address_decimal_format())
    }

    pub fn _broadcast_address_binary_format(&self) -> String {
        let tools = Ipv4Tools::new();
        tools.decimal_to_binary(&self.broadcast_address_decimal_format())
    }

    pub fn last_host_address_decimal_format(&self) -> [u8; 4] {
        let tools = Ipv4Tools::new();
        tools.get_last_host_address(&self.network_address_decimal_format(), self.cidr())
    }

    pub fn last_host_address_string_format(&self) -> String {
        let tools = Ipv4Tools::new();
        tools.decimal_to_string(&self.last_host_address_decimal_format())
    }

    pub fn _last_host_address_binary_format(&self) -> String {
        let tools = Ipv4Tools::new();
        tools.decimal_to_binary(&self.last_host_address_decimal_format())
    }

    pub fn class(&self) -> String {
        let tools = Ipv4Tools::new();
        tools.get_class(&self.decimal_format(), self.cidr())
    }

    pub fn role(&self) -> String {
        let tools = Ipv4Tools::new();
        tools.get_role(&self.decimal_format(), self.cidr())
    }

    pub fn scope(&self) -> String {
        let tools = Ipv4Tools::new();
        tools.get_scope(&self.decimal_format(), self.cidr())
    }

}

impl fmt::Display for Ipv4 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Class: {}\nRole: {}\nScope: {}\nAddress IP: {}\nCIDR: {}\nMax users: {}\nSubnet Mask: {}\nNetwork: {}\nFirst host address: {}\nLast host address: {}\nBroadcast address: {}", 
            self.class(),
            self.role(),
            self.scope(),
            self.string_format(),
            self.cidr(),
            self.max_users(),
            self.subnet_mask_string_format(),
            self.network_address_string_format(),
            self.first_host_address_string_format(),
            self.last_host_address_string_format(),
            self.broadcast_address_string_format()
        )
    }
}
