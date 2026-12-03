extern crate dmm_tools;

use dmm_tools::dmm::Prefab;
use pyo3::exceptions::{PyIndexError, PyKeyError, PyRuntimeError, PyValueError};
use pyo3::types::{PyAnyMethods, PyDict, PyList, PyString};
use pyo3::{Bound, IntoPyObjectExt, Py, PyAny, PyErr, PyResult, Python, pyclass, pymethods};
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

use crate::dmm::{Address, Dmm};
use crate::helpers::{constant_to_python_value, python_value_to_constant};
use crate::path;

/// An individual map tile definition.
#[gen_stub_pyclass]
#[pyclass(module = "avulto")]
pub struct Tile {
    pub(crate) dmm: Py<Dmm>,
    pub(crate) addr: Address,
}

#[gen_stub_pymethods]
#[pymethods]
impl Tile {
    /// Add a prefab with the given *path* at *index*.
    pub fn add_path(&mut self, index: i32, entry: &Bound<PyAny>, py: Python<'_>) -> PyResult<()> {
        let mut dmm = self.dmm.borrow_mut(py);
        let key = match self.addr {
            Address::Key(k) => k,
            Address::Coords(c) => dmm.map[c],
        };

        let path = if let Ok(val) = entry.extract::<path::TypePath>() {
            val.rel
        } else if let Ok(pystr) = entry.cast::<PyString>() {
            pystr.to_string()
        } else {
            return Err(PyRuntimeError::new_err("invalid path"));
        };

        let prefabs = dmm
            .map
            .dictionary
            .get_mut(&key)
            .ok_or_else(|| PyRuntimeError::new_err("invalid key"))?;

        prefabs.insert(
            index as usize,
            Prefab {
                path,
                vars: Default::default(),
            },
        );
        Ok(())
    }

    /// Returns the path of the tile's area. Returns only the first area if
    /// multiple exist.
    #[getter]
    pub fn area_path(&self, py: Python<'_>) -> PyResult<path::TypePath> {
        let map = &self.dmm.borrow(py).map;
        let key = match self.addr {
            Address::Key(k) => k,
            Address::Coords(c) => map[c],
        };
        let prefabs = &map.dictionary[&key];
        for p in prefabs.iter() {
            if p.path.starts_with("/area") {
                return path::TypePath::new(p.path.as_str());
            }
        }

        Err(PyRuntimeError::new_err(format!(
            "no area on tile {}",
            match self.addr {
                Address::Key(k) => map.format_key(k).to_string(),
                Address::Coords(c) => c.to_string(),
            }
        )))
    }

    /// Convert the tile definition to a Python data structure.
    ///
    /// The result of *convert* is completely disassociated from the map tile
    /// definition, and modifying it will have no effect on the original tile.
    pub fn convert(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let mut out: Vec<Bound<PyDict>> = Vec::new();

        let map = &self.dmm.borrow(py).map;
        let key = match self.addr {
            Address::Key(k) => k,
            Address::Coords(c) => map[c],
        };
        let prefabs = &map.dictionary[&key];

        for prefab in prefabs {
            let d = PyDict::new(py);
            d.set_item("name", prefab.path.clone())?;

            if !prefab.vars.is_empty() {
                let mut vars: Vec<Bound<PyDict>> = Vec::new();
                for (name, constant) in prefab.vars.iter() {
                    let var = PyDict::new(py);
                    var.set_item("name", name)?;
                    var.set_item("value", constant_to_python_value(constant)?)?;
                    vars.push(var);
                }
                d.set_item("vars", vars)?;
            }

            out.push(d);
        }

        Ok(PyList::new(py, out)?.into_any().unbind())
    }

    /// Deletes the prefab at *index*.
    pub fn del_prefab(&self, index: i32, py: Python<'_>) -> PyResult<()> {
        let mut dmm = self.dmm.borrow_mut(py);
        let key = match self.addr {
            Address::Key(k) => k,
            Address::Coords(c) => dmm.map[c],
        };

        let prefabs = dmm
            .map
            .dictionary
            .get_mut(&key)
            .ok_or_else(|| PyRuntimeError::new_err("invalid key"))?;
        prefabs.remove(index as usize);
        Ok(())
    }

    pub fn del_prefab_var(&self, index: i32, name: String, py: Python<'_>) -> PyResult<()> {
        let mut dmm = self.dmm.borrow_mut(py);
        let key = match self.addr {
            Address::Key(k) => k,
            Address::Coords(c) => dmm.map[c],
        };

        let prefabs = dmm
            .map
            .dictionary
            .get_mut(&key)
            .ok_or_else(|| PyRuntimeError::new_err("invalid key"))?;

        prefabs[index as usize].vars.shift_remove(&name);
        Ok(())
    }

    /// Return the indexes of the prefabs prefixed with the given path *prefix*.
    /// If exact is True, then the prefab path must match exactly.
    #[pyo3(signature = (prefix, exact=false))]
    pub fn find(&self, prefix: &Bound<PyAny>, exact: bool, py: Python<'_>) -> PyResult<Vec<i32>> {
        let mut vec = Vec::new();
        let map = &self.dmm.borrow(py).map;

        let key = match self.addr {
            Address::Key(k) => k,
            Address::Coords(c) => map[c],
        };

        let prefix_str = if let Ok(v) = prefix.extract::<path::TypePath>() {
            v.rel
        } else if let Ok(pystr) = prefix.cast::<PyString>() {
            pystr.to_string()
        } else {
            return Err(PyErr::new::<PyValueError, &str>("not a valid path"));
        };

        if let Some(p) = map.dictionary.get(&key) {
            for (idx, prefab) in p.iter().enumerate() {
                let matches = prefab.path.eq(&prefix_str)
                    || (!exact
                        && prefab.path.starts_with(&prefix_str)
                        && prefab.path.as_bytes().get(prefix_str.len()) == Some(&b'/'));
                if matches {
                    vec.push(idx as i32);
                }
            }
        }

        Ok(vec)
    }

    /// Returns the index of the only prefab with the given *prefix*, or None if
    /// no such prefab exists. Raises an error if there is more than one prefab
    /// with the given prefix. If exact is True, then the prefab path must match
    /// exactly.
    #[pyo3(signature = (prefix, exact=false))]
    pub fn only(
        &self,
        prefix: &Bound<PyAny>,
        exact: bool,
        py: Python<'_>,
    ) -> PyResult<Option<i32>> {
        let result = self.find(prefix, exact, py)?;
        match result.len().cmp(&1) {
            std::cmp::Ordering::Less => Ok(None),
            std::cmp::Ordering::Equal => Ok(Some(result[0])),
            std::cmp::Ordering::Greater => Err(PyRuntimeError::new_err(format!(
                "found {} matches on tile, not 0 or 1",
                result.len()
            ))),
        }
    }

    /// Return the path of the prefab at *index*.
    pub fn prefab_path(&self, index: i32, py: Python<'_>) -> PyResult<path::TypePath> {
        let map = &self.dmm.borrow(py).map;
        let key = match self.addr {
            Address::Key(k) => k,
            Address::Coords(c) => map[c],
        };
        let prefabs = &map.dictionary[&key];
        if index as usize >= prefabs.len() {
            return Err(PyIndexError::new_err("list index out of range"));
        }

        let binding = prefabs[index as usize].path.clone();
        let s = binding.as_str();
        path::TypePath::new(s)
    }

    /// Return the value of the property *name* on the prefab at *index*.
    ///
    /// Raises an error if the property does not exist. For a method that
    /// returns a default if the property does not exist, see `get_prefab_var`.
    pub fn prefab_var(&self, index: i32, name: String, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let map = &self.dmm.borrow(py).map;
        let key = match self.addr {
            Address::Key(k) => k,
            Address::Coords(c) => map[c],
        };
        let prefabs = &map.dictionary[&key];
        if index as usize >= prefabs.len() {
            return Err(PyIndexError::new_err("list index out of range"));
        }
        let prefab = &prefabs[index as usize];
        let val = prefab
            .vars
            .get(&name)
            .ok_or_else(|| PyKeyError::new_err(format!("no varedit {}", name)))?;

        constant_to_python_value(val)
    }

    /// Returns the value of the property *name* on the prefab at *index*. If
    /// the property does not exist, return *default*.
    #[pyo3(signature = (index, name, default=None))]
    pub fn get_prefab_var(
        &self,
        index: i32,
        name: String,
        default: Option<&Bound<PyAny>>,
        py: Python<'_>,
    ) -> PyResult<Py<PyAny>> {
        let map = &self.dmm.borrow(py).map;
        let key = match self.addr {
            Address::Key(k) => k,
            Address::Coords(c) => map[c],
        };
        let prefabs = &map.dictionary[&key];
        if index as usize >= prefabs.len() {
            return Err(PyIndexError::new_err("list index out of range"));
        }

        let vars = &prefabs[index as usize].vars;
        if let Some(val) = vars.get(&name) {
            return constant_to_python_value(val);
        }

        if let Some(t) = default {
            return t.into_py_any(py);
        }

        Ok(py.None())
    }

    /// Return the list of variable names on the prefab at *index*.
    pub fn prefab_vars(&self, index: i32, py: Python<'_>) -> PyResult<Vec<String>> {
        let map = &self.dmm.borrow(py).map;
        let mut vec = Vec::new();
        let key = match self.addr {
            Address::Key(k) => k,
            Address::Coords(c) => map[c],
        };
        let prefabs = &map.dictionary[&key];
        if index as usize >= prefabs.len() {
            return Err(PyIndexError::new_err("list index out of range"));
        }

        prefabs[index as usize].vars.iter().for_each(|(name, _)| {
            vec.push(name.clone());
        });

        Ok(vec)
    }

    /// Set the value of the variable *name* to *val* at *index*.
    pub fn set_prefab_var(
        &self,
        atom_index: i32,
        name: String,
        val: &Bound<PyAny>,
        py: Python<'_>,
    ) -> PyResult<()> {
        let mut dmm = self.dmm.borrow_mut(py);
        let key = match self.addr {
            Address::Key(k) => k,
            Address::Coords(c) => dmm.map[c],
        };

        let prefab = dmm
            .map
            .dictionary
            .get_mut(&key)
            .ok_or_else(|| PyRuntimeError::new_err("invalid key"))?
            .get_mut(atom_index as usize)
            .ok_or_else(|| PyRuntimeError::new_err("invalid index"))?;

        let constant = python_value_to_constant(val)
            .ok_or_else(|| PyRuntimeError::new_err("unsupported value type"))?;

        prefab.vars.insert(name, constant);
        Ok(())
    }

    /// Set the path of the prefab at *index* to *path*.
    pub fn set_path(&self, index: i32, path: &Bound<PyAny>, py: Python<'_>) -> PyResult<()> {
        let mut dmm = self.dmm.borrow_mut(py);
        let key = match self.addr {
            Address::Key(k) => k,
            Address::Coords(c) => dmm.map[c],
        };

        let path = if let Ok(val) = path.extract::<path::TypePath>() {
            val.rel
        } else if let Ok(pystr) = path.cast::<PyString>() {
            pystr.to_string()
        } else {
            return Err(PyRuntimeError::new_err("invalid path"));
        };

        let prefabs = dmm
            .map
            .dictionary
            .get_mut(&key)
            .ok_or_else(|| PyRuntimeError::new_err("invalid key"))?;
        prefabs[index as usize].path = path;
        Ok(())
    }

    /// Returns the path of the tile's turf. Returns only the first area if
    /// multiple exist.
    #[getter]
    pub fn turf_path(&self, py: Python<'_>) -> PyResult<path::TypePath> {
        let map = &self.dmm.borrow(py).map;
        let key = match self.addr {
            Address::Key(k) => k,
            Address::Coords(c) => map[c],
        };
        let prefabs = &map.dictionary[&key];
        for p in prefabs.iter() {
            if p.path.starts_with("/turf") {
                return path::TypePath::new(p.path.as_str());
            }
        }

        Err(PyRuntimeError::new_err(format!(
            "no turf on tile {}",
            match self.addr {
                Address::Key(k) => map.format_key(k).to_string(),
                Address::Coords(c) => c.to_string(),
            }
        )))
    }

    fn make_unique(&mut self, py: Python<'_>) -> PyResult<()> {
        let mut dmm = self.dmm.borrow_mut(py);

        match self.addr {
            Address::Key(_) => {
                return Err(PyErr::new::<PyRuntimeError, &str>(
                    "can only make Tiles from DMM#tiledef(x, y, z) unique",
                ));
            }
            Address::Coords(c) => {
                let new_key = dmm.generate_new_key();
                let dim = dmm.map.grid.dim();
                let current_dict = dmm.map.dictionary[&dmm.map[c]].clone();
                dmm.map.dictionary.insert(new_key, current_dict);
                dmm.map.grid[(c.z as usize - 1, dim.1 - c.y as usize, c.x as usize - 1)] = new_key;
            }
        }
        Ok(())
    }

    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let map = &self.dmm.borrow(py).map;
        Ok(format!(
            "<Tile {}>",
            match self.addr {
                Address::Key(k) => map.format_key(k).to_string(),
                Address::Coords(c) => c.to_string(),
            }
        ))
    }

    fn __eq__(&self, other: &Bound<PyAny>, py: Python<'_>) -> bool {
        let map = &self.dmm.borrow(py).map;
        let key = match self.addr {
            Address::Key(k) => k,
            Address::Coords(c) => map[c],
        };
        let prefabs = &map.dictionary[&key];
        if let Ok(other) = other.extract::<Py<Self>>() {
            let otile = &other.bind(py).borrow();
            let omap = &otile.dmm.borrow(py).map;
            let okey = match otile.addr {
                Address::Key(k) => k,
                Address::Coords(c) => omap[c],
            };
            let oprefabs = &omap.dictionary[&okey];

            for (f, s) in prefabs.iter().zip(oprefabs.iter()) {
                if !f.eq(s) {
                    return false;
                }
            }

            true
        } else {
            false
        }
    }

    fn __ne__(&self, other: &Bound<PyAny>, py: Python<'_>) -> bool {
        !self.__eq__(other, py)
    }
}
