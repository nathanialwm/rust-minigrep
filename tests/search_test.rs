use rust_minigrep::{search, Line};

#[test]
fn test_search_simple() {
    let query = "duct";
    let contents = "\
Rust:
safe, fast, productive.
Pick three.";
    let results = search(query, contents, false);
    let expected = vec![
        Line {
            text: "safe, fast, productive.",
            number: 2,
            query_at: 16,
        }
    ];
    assert_eq!(expected, results);
}

#[test]
fn test_search_complex() {
    let query = "three";
    let contents = "\
Rust:
three flowers for the bee
safe, fast, productive.
Pick three.
Idea number three.
what about me?
you are your own worst enemy.
I have three worst enemies.
That is now how the word worst works.
that is three words that start with w!";
    let results = search(query, contents, false);
    let expected = vec![
        Line {
            text: "three flowers for the bee",
            number: 2,
            query_at: 1,
        },
        Line {
            text: "Pick three.",
            number: 4,
            query_at: 6,
        },
        Line {
            text: "Idea number three.",
            number: 5,
            query_at: 13,
        },
        Line {
            text: "I have three worst enemies.",
            number: 8,
            query_at: 8,
        },
        Line {
            text: "that is three words that start with w!",
            number: 10,
            query_at: 9,
        },
    ];
    assert_eq!(expected, results);
}

#[test]
fn test_search_case_sensitive() {
    let query = "rUSt";
    let contents = "\
Rust:
safe, fast, productive.
Pick three.";
    let results = search(query, contents, true);
    let expected = vec![
        Line {
            text: "Rust:",
            number: 1,
            query_at: 1,
        }
    ];
    assert_eq!(expected, results);
}

#[test]
fn test_punctual() {
    let query = "e, fast";
    let contents = "\
Rust:
safe, fast, productive.
agile, fast, fast, reliable.
denial, fast, and deception.
aware, fast, and responsive.";
    let results = search(query, contents, false);
    let expected = vec![
        Line {
            text: "safe, fast, productive.",
            number: 2,
            query_at: 4,
        },
        Line {
            text: "agile, fast, fast, reliable.",
            number: 3,
            query_at: 5,
        },
        Line {
            text: "aware, fast, and responsive.",
            number: 5,
            query_at: 5,
        },
    ];
    assert_eq!(expected, results);
}

#[test]
fn test_true_punctual() {
    let query = ",";
    let contents = "\
................,............
................................
......................
...,..........................,
......................";
    let results = search(query, contents, false);
    let expected = vec![
        Line {
            text: "................,............",
            number: 1,
            query_at: 17,
        },
        Line {
            text: "...,..........................,",
            number: 4,
            query_at: 4,
        },

    ];
    assert_eq!(expected, results);
}