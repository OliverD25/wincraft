//! Every card number here is a made-up test number.

use super::*;

/// (number, expiry, code, holder) of what `find` read, empty when missing.
fn read(notes: &str) -> Option<(String, String, String, String)> {
    find(notes).map(|full| {
        (
            full.number.expose().to_string(),
            full.expiry.expose().to_string(),
            full.code.expose().to_string(),
            full.holder.expose().to_string(),
        )
    })
}

fn fields(
    number: &str,
    expiry: &str,
    code: &str,
    holder: &str,
) -> (String, String, String, String) {
    (
        number.to_string(),
        expiry.to_string(),
        code.to_string(),
        holder.to_string(),
    )
}

#[test]
fn the_luhn_check_takes_good_numbers_only() {
    assert!(luhn(&[4, 2, 4, 2, 4, 2, 4, 2, 4, 2, 4, 2, 4, 2, 4, 2]));
    assert!(!luhn(&[4, 2, 4, 2, 4, 2, 4, 2, 4, 2, 4, 2, 4, 2, 4, 3]));
}

#[test]
fn a_number_in_groups_of_four_with_expiry_and_code_on_their_own_lines() {
    let notes = "4111 1111 1111 1111\n12/27\n123";
    assert_eq!(
        read(notes),
        Some(fields("4111111111111111", "12/2027", "123", ""))
    );
}

#[test]
fn numbers_with_dashes_or_no_spaces_and_amex_length() {
    assert_eq!(
        read("card: 5555-5555-5555-4444").map(|f| f.0),
        Some("5555555555554444".to_string())
    );
    assert_eq!(
        read("4012888888881881").map(|f| f.0),
        Some("4012888888881881".to_string())
    );
    assert_eq!(
        read("Amex 3782 822463 10005").map(|f| f.0),
        Some("378282246310005".to_string())
    );
}

#[test]
fn no_valid_number_means_no_card() {
    assert_eq!(read(""), None);
    assert_eq!(read("4111 1111 1111 1112\n12/27\ncvv 123"), None);
    assert_eq!(read("12/27 cvv 123"), None);
    assert_eq!(read("phone +380 67 123 45 67"), None);
    assert_eq!(read("1234 5678"), None);
}

#[test]
fn the_first_valid_number_is_taken() {
    let notes = "old: 4111 1111 1111 1112\nnew: 4242 4242 4242 4242\nnext: 5555 5555 5555 4444";
    assert_eq!(
        read(notes).map(|f| f.0),
        Some("4242424242424242".to_string())
    );
}

#[test]
fn a_run_that_goes_on_into_the_code_still_finds_the_number() {
    assert_eq!(
        read("4111 1111 1111 1111 123"),
        Some(fields("4111111111111111", "", "123", ""))
    );
}

#[test]
fn expiry_forms_become_month_slash_full_year() {
    for (text, want) in [
        ("exp 03/29", "03/2029"),
        ("exp 03/2029", "03/2029"),
        ("exp 03-29", "03/2029"),
        ("exp 03.29", "03/2029"),
        ("exp 03-2029", "03/2029"),
    ] {
        let notes = format!("4242424242424242\n{text}");
        assert_eq!(read(&notes).map(|f| f.1), Some(want.to_string()), "{text}");
    }
}

#[test]
fn months_out_of_range_and_full_dates_are_not_an_expiry() {
    for text in [
        "13/27",
        "00/27",
        "opened 12.05.2024",
        "2024-12-05",
        "12/1999",
    ] {
        let notes = format!("4242424242424242\n{text}");
        assert_eq!(read(&notes).map(|f| f.1), Some(String::new()), "{text}");
    }
}

#[test]
fn a_labelled_code_in_any_case_and_language() {
    for text in [
        "CVV: 987",
        "cvv2 - 987",
        "CVC2/CVV2: 987",
        "Security code 987",
        "cid=987",
        "Code: 987",
        "\u{41a}\u{43e}\u{434}: 987",
        "\u{43a}\u{43e}\u{434} CVV 987",
    ] {
        let notes = format!("4242 4242 4242 4242\n{text}\nbranch 111 and 222");
        assert_eq!(read(&notes).map(|f| f.2), Some("987".to_string()), "{text}");
    }
    let amex = read("378282246310005 CID 1234").unwrap();
    assert_eq!(amex.2, "1234");
}

#[test]
fn a_pin_code_is_not_a_security_code() {
    let notes = "4242 4242 4242 4242\nPIN code: 4321\nfloor 7";
    assert_eq!(read(notes).map(|f| f.2), Some(String::new()));
}

#[test]
fn an_unlabelled_code_must_be_the_only_three_digit_group() {
    let one = "4242 4242 4242 4242 12/27 456";
    assert_eq!(read(one).map(|f| f.2), Some("456".to_string()));
    let two = "4242 4242 4242 4242\n456\nroom 789";
    assert_eq!(read(two).map(|f| f.2), Some(String::new()));
    let none = "4242 4242 4242 4242\n12/27";
    assert_eq!(read(none).map(|f| f.2), Some(String::new()));
}

#[test]
fn a_name_comes_only_after_a_label_at_the_start_of_a_line() {
    for (text, want) in [
        ("Name: ANNA EXAMPLE", "ANNA EXAMPLE"),
        ("Cardholder: Anna Example", "Anna Example"),
        ("card holder name - Anna Example ", "Anna Example"),
        ("- Holder: Anna", "Anna"),
        (
            "\u{406}\u{43c}'\u{44f}: \u{410}\u{43d}\u{43d}\u{430}",
            "\u{410}\u{43d}\u{43d}\u{430}",
        ),
        (
            "\u{412}\u{43b}\u{430}\u{441}\u{43d}\u{438}\u{43a}: Anna",
            "Anna",
        ),
    ] {
        let notes = format!("4242 4242 4242 4242\n{text}");
        assert_eq!(read(&notes).map(|f| f.3), Some(want.to_string()), "{text}");
    }
    for text in [
        "ANNA EXAMPLE",
        "Username: anna",
        "the name is Anna",
        "Name:",
    ] {
        let notes = format!("4242 4242 4242 4242\n{text}");
        assert_eq!(read(&notes).map(|f| f.3), Some(String::new()), "{text}");
    }
}

#[test]
fn a_full_note_in_the_creators_style() {
    let notes = "Privat Universal\n5168 7420 0000 0004\n\u{442}\u{435}\u{440}\u{43c}\u{456}\u{43d} 08/28\nCVV 321\nName: Anna Example";
    match read(notes) {
        Some((number, expiry, code, holder)) => {
            assert_eq!(number.len(), 16);
            assert_eq!(expiry, "08/2028");
            assert_eq!(code, "321");
            assert_eq!(holder, "Anna Example");
        }
        None => panic!("the number should pass the Luhn check"),
    }
}

#[test]
fn the_last_four_digits_for_the_palette() {
    let full = find("4111 1111 1111 4248").unwrap();
    assert_eq!(last4(&full), "4248");
}
