use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};

/// Evaluates filter criteria against a list of tickets.
/// Returns indices of tickets that match ALL criteria.
pub fn filter_ticket_indices<'py>(
    tickets: &Bound<'py, PyList>,
    criteria: &Bound<'py, PyDict>,
) -> PyResult<Vec<usize>> {
    let mut matching = Vec::new();
    let num_tickets = tickets.len();

    // Extract criteria into a list of (key, expected_str)
    let mut string_criteria: Vec<(String, String)> = Vec::new();
    for (k, v) in criteria.iter() {
        let key: String = k.extract()?;
        let val_str = if let Ok(s) = v.extract::<String>() {
            s
        } else {
            v.to_string()
        };
        string_criteria.push((key, val_str.to_lowercase()));
    }

    if string_criteria.is_empty() {
        return Ok((0..num_tickets).collect());
    }

    for idx in 0..num_tickets {
        let ticket = tickets.get_item(idx)?;
        let mut matches_all = true;

        for (crit_key, expected_val) in &string_criteria {
            let actual_val: Option<String> = if let Ok(val) = ticket.get_item(crit_key) {
                if let Ok(s) = val.extract::<String>() {
                    Some(s.to_lowercase())
                } else if let Ok(attr) = val.getattr("value") {
                    Some(attr.extract::<String>().unwrap_or_default().to_lowercase())
                } else if let Ok(list) = val.extract::<Vec<String>>() {
                    // Check if expected_val is in list (e.g. labels)
                    if list.iter().any(|item| item.to_lowercase() == *expected_val) {
                        Some(expected_val.clone())
                    } else {
                        None
                    }
                } else {
                    Some(val.to_string().to_lowercase())
                }
            } else if let Ok(attr) = ticket.getattr(crit_key.as_str()) {
                if let Ok(s) = attr.extract::<String>() {
                    Some(s.to_lowercase())
                } else if let Ok(attr_val) = attr.getattr("value") {
                    Some(attr_val.extract::<String>().unwrap_or_default().to_lowercase())
                } else if let Ok(list) = attr.extract::<Vec<String>>() {
                    if list.iter().any(|item| item.to_lowercase() == *expected_val) {
                        Some(expected_val.clone())
                    } else {
                        None
                    }
                } else {
                    Some(attr.to_string().to_lowercase())
                }
            } else {
                None
            };

            match actual_val {
                Some(ref actual) if actual == expected_val => continue,
                _ => {
                    matches_all = false;
                    break;
                }
            }
        }

        if matches_all {
            matching.push(idx);
        }
    }

    Ok(matching)
}
