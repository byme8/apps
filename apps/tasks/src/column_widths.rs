use serde_json::{Map, Value};

use crate::cells;
use crate::tree::Column;

pub const KEY: &str = "column_widths";

#[derive(Clone, Copy, Default, Debug)]
pub struct Widths([Option<f32>; Column::ALL.len()]);

impl Widths {
    pub fn width(&self, column: Column) -> Option<f32> {
        cells::width(column).map(|default| self.0[column as usize].unwrap_or(default))
    }

    pub fn set(&mut self, column: Column, width: f32) {
        self.0[column as usize] = Some(width);
    }

    pub fn read(map: &Map<String, Value>) -> Widths {
        let mut widths = Widths::default();
        let Some(saved) = map.get(KEY).and_then(Value::as_object) else {
            return widths;
        };
        for (key, value) in saved {
            if let (Some(column), Some(width)) = (Column::from_key(key), value.as_f64())
                && cells::width(column).is_some()
                && width.is_finite()
                && width > 0.0
            {
                widths.set(column, width as f32);
            }
        }
        widths
    }

    pub fn write(&self, map: &Map<String, Value>) -> Value {
        let mut saved = map
            .get(KEY)
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        for c in Column::ALL {
            if let Some(w) = self.0[c as usize] {
                saved.insert(c.key().to_owned(), Value::from(f64::from(w)));
            }
        }
        Value::Object(saved)
    }
}
