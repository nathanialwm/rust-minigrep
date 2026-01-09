mod config;
pub use config::Config;

pub fn search<'a>(query: &str , contents: &'a str, case_insensitive: bool) -> Vec<Line<'a>> {
    if case_insensitive {
        return contents
            .lines()
            .enumerate()
            .filter_map(|(index, line)| {
                // Check if line matches
                if line.to_lowercase().contains(&query.to_lowercase()) {
                    Some(Line {
                        text: line,
                        number: index + 1, 
                        query_at: line.find(query).unwrap_or(0) + 1,  // position of match
                    })
                } else {
                    None
                }
            })
            .collect()
    }
    else {
        return contents
            .lines()
            .enumerate()
            .filter_map(|(index, line)| {
                // Check if line matches
                if line.contains(query) {
                    Some(Line {
                        text: line,
                        number: index + 1, 
                        query_at: line.find(query).unwrap_or(0) + 1,  // position of match
                    })
                } else {
                    None
                }
            })
            .collect()
    }
}

#[derive(Debug, PartialEq)]
pub struct Line<'a> {
    pub text: &'a str,
    pub number: usize,
    pub query_at: usize,
}