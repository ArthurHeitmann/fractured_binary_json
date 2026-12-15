use std::borrow::Cow;

use pyo3::{
    conversion::IntoPyObjectExt,
    create_exception,
    prelude::*,
    types::{PyDict, PyFloat, PyList, PyString},
};
use serde_json::{Map, Number, Value};

use ::frac_json as fj;

create_exception!(frac_json, FracJsonError, pyo3::exceptions::PyException);

#[pyfunction]
#[pyo3(signature = (object, global_keys_table_bytes=None, compression_level=None, zstd_dict=None))]
pub fn encode(
    py: Python,
    object: Py<PyAny>,
    global_keys_table_bytes: Option<Vec<u8>>,
    compression_level: Option<i32>,
    zstd_dict: Option<Vec<u8>>,
) -> PyResult<Cow<'static, [u8]>> {
    let value = py_to_json(py, object.bind(py)).map_err(FracJsonError::new_err)?;
    fj::encode(
        &value,
        global_keys_table_bytes.as_deref(),
        compression_level,
        zstd_dict.as_deref(),
    )
    .map(Cow::from)
    .map_err(FracJsonError::new_err)
}

#[pyfunction]
#[pyo3(signature = (frac_json_bytes, global_keys_table_bytes=None, zstd_dict=None))]
pub fn decode(
    py: Python,
    frac_json_bytes: Vec<u8>,
    global_keys_table_bytes: Option<Vec<u8>>,
    zstd_dict: Option<Vec<u8>>,
) -> PyResult<Py<PyAny>> {
    let value = fj::decode(
        frac_json_bytes.as_slice(),
        global_keys_table_bytes.as_deref(),
        zstd_dict.as_deref(),
    )
    .map_err(FracJsonError::new_err)?;
    json_to_py(py, &value).map_err(FracJsonError::new_err)
}

#[pyfunction]
pub fn keys_table_from_keys(keys: Vec<String>) -> PyResult<Cow<'static, [u8]>> {
    fj::global_table_from_keys(keys)
        .map(Cow::from)
        .map_err(FracJsonError::new_err)
}

#[pyfunction]
#[pyo3(signature = (object, max_count=None, occurrence_cutoff=None))]
pub fn keys_table_from_json(
    py: Python,
    object: Py<PyAny>,
    max_count: Option<i64>,
    occurrence_cutoff: Option<i64>,
) -> PyResult<Cow<'static, [u8]>> {
    let value = py_to_json(py, object.bind(py)).map_err(FracJsonError::new_err)?;
    fj::global_table_from_json_limited(
        &value,
        to_usize("max_count", max_count).map_err(FracJsonError::new_err)?,
        to_usize("occurrence_cutoff", occurrence_cutoff).map_err(FracJsonError::new_err)?,
    )
    .map(Cow::from)
    .map_err(FracJsonError::new_err)
}

fn to_usize(name: &str, value: Option<i64>) -> Result<Option<usize>, String> {
    match value {
        None => Ok(None),
        Some(v) if v < 0 => Err(format!("{name} must not be negative, got {v}")),
        Some(v) => Ok(Some(v as usize)),
    }
}

#[pymodule]
mod frac_json {
    use pyo3::prelude::*;

    #[pymodule_export]
    use super::encode;
    #[pymodule_export]
    use super::decode;
    #[pymodule_export]
    use super::keys_table_from_keys;
    #[pymodule_export]
    use super::keys_table_from_json;

    #[pymodule_init]
    fn init(m: &Bound<'_, PyModule>) -> PyResult<()> {
        m.add("FracJsonError", m.py().get_type::<super::FracJsonError>())?;
        Ok(())
    }
}

fn py_to_json(py: Python, obj: &Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    macro_rules! return_cast {
        ($t:ty, $f:expr) => {
            if let Ok(val) = obj.cast::<$t>() {
                return $f(val);
            }
        };
    }

    macro_rules! return_to_value {
        ($t:ty) => {
            if let Ok(val) = obj.extract::<$t>() {
                return serde_json::value::to_value(val).map_err(|error| format!("{}", error));
            }
        };
    }

    // primitives
    if obj.is_none() {
        return Ok(Value::Null);
    }
    return_to_value!(String);
    return_to_value!(bool);
    return_to_value!(u64);
    return_to_value!(i64);
    return_cast!(PyFloat, |x: &Bound<PyFloat>| {
        match Number::from_f64(x.value()) {
            Some(n) => Ok(Value::Number(n)),
            None => Err("Failed to convert float to JSON number".to_string()),
        }
    });

    // dict
    return_cast!(PyDict, |x: &Bound<PyDict>| {
        let mut map = Map::new();
        for (key_obj, value) in x.iter() {
            let key = if let Ok(val) = key_obj.cast::<PyString>() {
                Ok(val.to_str().map_err(|e| e.to_string())?)
            } else {
                match key_obj.str() {
                    Ok(val) => Err(format!(
                        "Failed to convert key {} to string",
                        val.to_string()
                    )),
                    Err(_) => Err("Failed to convert key to string".to_string()),
                }
            };
            map.insert(key?.to_string(), py_to_json(py, &value)?);
        }
        Ok(Value::Object(map))
    });

    // list
    return_cast!(PyList, |x: &Bound<PyList>| Ok(Value::Array(
        x.iter()
            .map(|x| py_to_json(py, &x))
            .collect::<Result<Vec<_>, _>>()?
    )));

    // At this point we can't cast it, set up the error object
    Err(obj
        .get_type()
        .name()
        .map(|name| format!("Failed to convert {} to JSON", name.to_string_lossy()))
        .unwrap_or_else(|_| "Failed to convert object to JSON".to_string()))
}

fn json_to_py(py: Python, value: &serde_json::Value) -> Result<Py<PyAny>, String> {
    match value {
        Value::Null => Ok(py.None()),
        Value::Bool(b) => b.into_py_any(py).map_err(|err| err.to_string()),
        Value::Number(n) => {
            if let Some(n) = n.as_u64() {
                n.into_py_any(py).map_err(|err| err.to_string())
            } else if let Some(n) = n.as_i64() {
                n.into_py_any(py).map_err(|err| err.to_string())
            } else if let Some(n) = n.as_f64() {
                n.into_py_any(py).map_err(|err| err.to_string())
            } else {
                Err("Failed to convert JSON number to Python number".to_string())
            }
        }
        Value::String(s) => s.into_py_any(py).map_err(|err| err.to_string()),
        Value::Array(a) => {
            let list = PyList::empty(py);
            for item in a {
                list.append(json_to_py(py, item)?)
                    .map_err(|err| err.to_string())?;
            }
            Ok(list.into_any().unbind())
        }
        Value::Object(o) => {
            let dict = PyDict::new(py);
            for (key, value) in o {
                dict.set_item(key, json_to_py(py, value)?)
                    .map_err(|err| err.to_string())?;
            }
            Ok(dict.into_any().unbind())
        }
    }
}
