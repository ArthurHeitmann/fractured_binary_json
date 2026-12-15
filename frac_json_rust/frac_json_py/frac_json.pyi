from typing import Optional, List, Any, Union

json_type = Union[dict, list, str, int, float, bool, None]

class FracJsonError(Exception):
    ...

def encode(
    object: json_type,
    global_keys_table_bytes: Optional[bytes] = None,
    compression_level: Optional[int] = None,
    zstd_dict: Optional[bytes] = None,
) -> bytes:
    ...

def decode(
    frac_json_bytes: bytes,
    global_keys_table_bytes: Optional[bytes] = None,
    zstd_dict: Optional[bytes] = None,
) -> json_type:
    ...

def keys_table_from_keys(keys: List[str]) -> bytes:
    ...

def keys_table_from_json(
    object: json_type,
    max_count: Optional[int] = None,
    occurrence_cutoff: Optional[int] = None,
) -> bytes:
    ...
