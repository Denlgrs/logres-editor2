use std::io::Read;
use std::net::TcpStream;

pub fn hex_string_to_bytes(hex_string: &str) -> Vec<u8> {
        let hex_string = hex_string.trim_start_matches("0x"); // "0x" プレフィックスを取り除く
        let mut bytes = Vec::new();
    
        for i in (0..hex_string.len()).step_by(2) {
            let byte_str = &hex_string[i..(i + 2)];
            let byte = u8::from_str_radix(byte_str, 16).unwrap();
            bytes.push(byte);
        }
    
        return bytes;
    }

#[allow(non_snake_case)]
pub fn slice_to_String(slice: &mut [u8], length: u32) -> String {
        match String::from_utf8(slice[0..(length as usize)].to_vec()) {
                Ok(string) => {string},
                Err(error) => {error.to_string()},
        }
}

pub fn read_string_from_stream(stream: &mut TcpStream) -> String {
        let mut buffer = [0; 256];
        let bytes_read = stream.read(&mut buffer).unwrap();
        return String::from_utf8(buffer[0..bytes_read].to_vec()).unwrap();
    }