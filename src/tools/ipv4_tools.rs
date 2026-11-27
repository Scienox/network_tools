/// Tool for IPv4 address manipulation
///
/// Provides methods for validating, converting, and analyzing IPv4 addresses.
pub struct Ipv4Tools {}

impl Ipv4Tools {
    pub fn new() -> Self {
        Self {}
    }
    /// Checks if the given IP address is valid according to IPv4 standards.
    ///
    /// An IPv4 address is valid if all octets are between 0 and 255 inclusive.
    ///
    /// # Arguments
    ///
    /// * `decimal` - A slice of 4 integers representing the octets of an IPv4 address
    ///
    /// # Returns
    ///
    /// * `bool` - `true` if the IP address is valid, `false` otherwise
    pub fn is_decimal_valid(&self, _decimal: &[u8; 4]) -> bool {
        true
    }
    /// Checks if the given CIDR value is valid.
    ///
    /// A CIDR value is valid if it is between 0 and 32 inclusive.
    ///
    /// # Arguments
    ///
    /// * `cidr` - The CIDR value to validate (0-32)
    ///
    /// # Returns
    ///
    /// * `bool` - `true` if the CIDR is valid, `false` otherwise
    pub fn is_cidr_valid(&self, cidr: u8) -> bool {
        if cidr > 32 {
            return false;
        }
        true
    }

    pub fn get_max_users(&self, cidr: u8) -> u64 {
        if cidr < 32 {
            2u64.pow(32 - cidr as u32) - 2u64
        } else {
            0u64
        }
    }
    /// Converts the given IP address from decimal to binary as string.
    /// 
    /// The binary representation uses 8 bits per octet separated by dots.
    /// 
    /// # Arguments
    /// 
    /// * `decimal` - A slice of 4 integers representing the octets of an IPv4 address
    /// 
    /// # Returns
    /// 
    /// * `String` - Binary representation of the IP address with dots as separators
    /// 
    /// # Example
    /// 
    /// ```
    /// let tools = Ipv4Tools::new();
    /// let ip = [192, 168, 1, 1];
    /// let binary = tools.decimal_to_binary(&ip);
    /// assert_eq!(binary, "11000000.10101000.00000001.00000001");
    /// ```
    pub fn decimal_to_binary(&self, decimal: &[u8; 4]) -> String {
        let mut binary = String::new();
        for (index, octet) in decimal.iter().enumerate() {
            let octet_str = format!("{:08b}", octet);
            binary.push_str(octet_str.as_str());
            if index < 3 {
                binary.push('.');
            }
        }
        binary
    }

    pub fn cidr_to_subnet_mask(&self, cidr: u8) -> [u8; 4] {
        let mut mask = [0; 4];
    
        for i in 0..4 {
            let bits_in_octet = if cidr as usize > i * 8 {
                std::cmp::min(cidr as usize - i * 8, 8)
            } else {
                0
            };
            
            if bits_in_octet > 0 {
                let mask_value = (1u16 << bits_in_octet) - 1;
                mask[i] = (mask_value << (8 - bits_in_octet)) as u8;
            }
        }
        mask
    }

    pub fn decimal_to_string(&self, decimal: &[u8; 4]) -> String {
        let mut string = String::new();
        for (index, octet) in decimal.iter().enumerate() {
            let octet_str = format!("{}", octet);
            string.push_str(octet_str.as_str());
            if index < 3 {
                string.push('.');
            }
        }
        string
    }

    pub fn string_to_decimal(&self, ip: &str) -> [u8; 4] {
        let mut decimal = [0; 4];
        let octets: Vec<&str> = ip.split('.').collect();
        for (index, octet_str) in octets.iter().enumerate() {
            let octet = octet_str.parse::<u8>().unwrap();
            decimal[index] = octet;
        }
        self.is_decimal_valid(&decimal);
        decimal
    }

    pub fn get_network_address(&self, ip: &[u8; 4], subnet_mask: &[u8; 4]) -> [u8; 4] {
        let mut network_address = [0; 4];
        for (index, &octet) in ip.iter().enumerate() {
            let network_octet = octet & subnet_mask[index];
            network_address[index] = network_octet
        }
        network_address
    }

    pub fn get_first_host_address(&self, network_address: &[u8; 4], cidr:u8) -> [u8; 4] {
        let network_sure = self.get_network_address(network_address, &self.cidr_to_subnet_mask(cidr));
        if cidr > 30 {
            return network_sure;
        }
        let mut first_host_address = network_sure.clone();
        first_host_address[3] += 1;
        first_host_address
    }

    pub fn get_broadcast_address(&self, network_address: &[u8; 4], cidr: u8) -> [u8; 4] {
        let network_sure = self.get_network_address(network_address, &self.cidr_to_subnet_mask(cidr));
        let mut broadcast_address = [0; 4];

        for (index, &octet) in network_sure.iter().enumerate() {
            let offset = if cidr as usize > index * 8 {
                std::cmp::min(cidr as usize - (index * 8), 8)
            } else {
                0
            };
            let offset = 8 - offset;
            let host_bit = (1u16 << offset) - 1;
            broadcast_address[index] = (octet as u16 + host_bit) as u8;
        }
        broadcast_address
    }

    pub fn get_last_host_address(&self, network_address: &[u8; 4], cidr:u8) -> [u8; 4] {
        let network_sure = self.get_network_address(network_address, &self.cidr_to_subnet_mask(cidr));
        if cidr > 30 {
            return network_sure;
        }
        let broadcast_address = self.get_broadcast_address(&network_sure, cidr);
        let mut broadcast_address_copy = broadcast_address.clone();
        broadcast_address_copy[3] -= 1;
        broadcast_address_copy
    }

    pub fn is_class_a(&self, ip_address: &[u8; 4]) -> bool {
        match ip_address[0] {
            0..=127 => true,
            _ => false 
        }
    }

    pub fn is_class_b(&self, ip_address: &[u8; 4]) -> bool {
        match ip_address[0] {
            128..=191 => true,
            _ => false 
        } 
    }

    pub fn is_class_c(&self, ip_address: &[u8; 4]) -> bool {
        match ip_address[0] {
            192..=223 => true,
            _ => false 
        }
    }

    pub fn is_class_d(&self, ip_address: &[u8; 4]) -> bool {
        match ip_address[0] {
            224..=239 => true,
            _ => false
        }
    }

    pub fn is_class_e(&self, ip_address: &[u8; 4]) -> bool {
        match ip_address[0] {
            240..=255 => true,
            _ => false
        }
    }

    pub fn is_address_private(&self, ip_address: &[u8; 4], cidr: u8) -> bool {
        if self.is_class_a(&ip_address) {
            if ip_address[0] == 10 && cidr >= 8 {
                return true;
            } else { return false; }
        }
        if self.is_class_b(&ip_address) {
            if ip_address[0] == 172 && cidr >= 12 {
                return match ip_address[1] {
                    16..=31 => true,
                    _ => false
                };
            } else { false; }
        }
        if self.is_class_c(&ip_address) {
            if ip_address[0] == 192 && cidr >= 16 {
                if ip_address[1] == 168 {
                    return true;
                } else { false }
            } else { false }
        }
        else {
            return false;
        }
    }

    pub fn is_address_non_standard(&self, ip_address: &[u8; 4], cidr: u8) -> bool {

        if self.is_cgnat_address(ip_address, 10) && cidr < 10 { return true }
        else if self.is_apipa_address(ip_address, 16) && cidr < 16 { return true }
        else if self.is_loopback_address(ip_address, 8) && cidr < 8 { return true }
        else if self.is_address_private(ip_address, 24) {
            if self.is_class_a(ip_address) && cidr < 8 { return true }
            else if self.is_class_b(ip_address) && cidr < 12 { return true } 
            else if self.is_class_c(ip_address) && cidr < 16 { return true }
            else { return false }
        }
        else if self.is_class_a(ip_address) && cidr < 8 { return true }
        else if self.is_class_b(ip_address) && cidr < 16 { return true } 
        else if self.is_class_c(ip_address) && cidr < 16 { return true }
        else if self.is_class_d(ip_address) && cidr < 4 { return true }
        else if self.is_class_e(ip_address) && cidr < 4 { return true }
        else { false }
    }

    pub fn is_multicast_address(&self, ip_address: &[u8; 4], cidr: u8) -> bool {
        if self.is_class_d(&ip_address) && cidr >= 4 { return true; } else { return false; }
    }

    pub fn is_reserved_address(&self, ip_address: &[u8; 4], cidr: u8) -> bool {
        if self.is_class_e(&ip_address) && cidr >= 4 { return true; } else { return false }
    }

    pub fn is_loopback_address(&self, ip_address: &[u8; 4], cidr: u8) -> bool {
        if ip_address[0] == 127 && cidr >= 8 { return true } else { false }
    }

    pub fn is_apipa_address(&self, ip_address: &[u8; 4], cidr: u8)-> bool {
        if ip_address[0] == 169 && ip_address[1] == 254 && cidr >= 16 { return true } else { false }
    }

    pub fn is_cgnat_address(&self, ip_address: &[u8; 4], cidr: u8)-> bool {
        if ip_address[0] == 100 &&  match ip_address[1] { 64..=127 => true, _ => false } && cidr >= 10 { return true } else { false }
    }

    pub fn is_broadcast_address(&self, ip_address: &[u8; 4], cidr: u8) -> bool {
        let broadcast = self.get_broadcast_address(&ip_address, cidr);
        if *ip_address == broadcast { return true } else { false }
    }

    pub fn is_network_address(&self, ip_address: &[u8; 4], cidr: u8) -> bool {
        let network = self.get_network_address(&ip_address, &self.cidr_to_subnet_mask(cidr));
        if *ip_address == network { return true } else { false }
    }

    pub fn get_role(&self, ip_address: &[u8;4], cidr: u8) -> String {
        if self.is_network_address(&ip_address, cidr) { "Network".to_string() } 
        else if self.is_broadcast_address(&ip_address, cidr) { "Broadcast".to_string() } 
        else { "Host".to_string()  }
    }

    pub fn get_scope(&self, ip_address: &[u8; 4], cidr: u8) -> String {
        if self.is_address_non_standard(ip_address, cidr) { return "Non-standard".to_string() }
        else if self.is_multicast_address(ip_address, cidr) { return "Multicast".to_string(); }  // >= 4
        else if self.is_reserved_address(ip_address, cidr) { return "Reserved".to_string() }  // >= 4
        else if self.is_loopback_address(ip_address, cidr) { return "Loopback".to_string() }  // >= 8
        else if self.is_cgnat_address(ip_address, cidr) { return "CGNAT".to_string(); }  // >= 10
        else if self.is_apipa_address(ip_address, cidr) { return "APIPA".to_string() }  // >= 16        
        else if self.is_address_private(ip_address, cidr) { return "Private".to_string() }
        
        else { return "Public".to_string() }
    }

    pub fn get_class(&self, ip_address: &[u8; 4], cidr: u8) -> String {
        if !self.is_cidr_valid(cidr) { panic!("Invalid CIDR"); }
        if self.is_class_a(&ip_address) { return "A".to_string(); }
        if self.is_class_b(&ip_address) { return "B".to_string(); }
        if self.is_class_c(&ip_address) { return "C".to_string(); }
        if self.is_class_d(&ip_address) { return "D".to_string(); }
        if self.is_class_e(&ip_address) { return "E".to_string(); }
        panic!("Invalid IP address");
    }

}
