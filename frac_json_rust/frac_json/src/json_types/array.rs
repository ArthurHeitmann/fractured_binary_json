use serde_json::Value;

use crate::{
    byte_stream::{ByteReader, ByteWriter},
    keys_table::{DecodeKeysTables, EncodeKeysTables},
};

use super::value::{read_value_at_depth, write_value, MAX_DEPTH};

pub fn read_array(
    bytes: &mut ByteReader,
    length: usize,
    keys_table: &mut DecodeKeysTables,
    depth: usize,
) -> Result<Value, String> {
    if length == 0 {
        return Ok(Value::Array(Vec::new()));
    }
    if depth >= MAX_DEPTH {
        return Err(format!("Maximum nesting depth of {MAX_DEPTH} exceeded"));
    }
    if length > bytes.remaining() {
        return Err(format!(
            "Array length {length} exceeds remaining {} bytes",
            bytes.remaining()
        ));
    }
    let mut array = Vec::with_capacity(length);
    for _ in 0..length {
        array.push(read_value_at_depth(bytes, keys_table, depth + 1)?);
    }
    return Ok(Value::Array(array));
}

pub fn write_array<'a, 'b: 'a, W: ByteWriter>(
    array: &'b Vec<Value>,
    bytes: &mut W,
    keys_table: &mut EncodeKeysTables<'a>,
) -> Result<(), String> {
    for value in array {
        write_value(value, bytes, keys_table)?;
    }
    Ok(())
}
