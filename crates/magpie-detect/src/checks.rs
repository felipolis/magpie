//! Check digits and randomness: the arithmetic behind several rules.

/// Whether a run of digits passes the Luhn check, as payment card numbers do.
pub(crate) fn luhn(digits: &[u8]) -> bool {
    let sum: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(index, &digit)| {
            let value = u32::from(digit);
            if index % 2 == 1 {
                let doubled = value * 2;
                if doubled > 9 { doubled - 9 } else { doubled }
            } else {
                value
            }
        })
        .sum();
    sum.is_multiple_of(10)
}

/// Whether eleven digits form a valid Brazilian CPF.
pub(crate) fn cpf(digits: &[u8]) -> bool {
    digits.len() == 11
        && !all_same(digits)
        && check_digit(&digits[..9], &[10, 9, 8, 7, 6, 5, 4, 3, 2]) == digits[9]
        && check_digit(&digits[..10], &[11, 10, 9, 8, 7, 6, 5, 4, 3, 2]) == digits[10]
}

/// Whether fourteen digits form a valid Brazilian CNPJ.
pub(crate) fn cnpj(digits: &[u8]) -> bool {
    digits.len() == 14
        && !all_same(digits)
        && check_digit(&digits[..12], &[5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2]) == digits[12]
        && check_digit(&digits[..13], &[6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2]) == digits[13]
}

/// The modulo-11 check digit both CPF and CNPJ use.
fn check_digit(digits: &[u8], weights: &[u32]) -> u8 {
    let sum: u32 = digits
        .iter()
        .zip(weights)
        .map(|(&digit, &weight)| u32::from(digit) * weight)
        .sum();
    let remainder = sum % 11;
    if remainder < 2 {
        0
    } else {
        // At most 9, since the remainder is at least 2.
        u8::try_from(11 - remainder).unwrap_or(0)
    }
}

/// Repeated digits pass both checks but are never real numbers.
fn all_same(digits: &[u8]) -> bool {
    digits.windows(2).all(|pair| pair[0] == pair[1])
}

/// The digits of a text, ignoring everything else.
pub(crate) fn digits_of(text: &str) -> Vec<u8> {
    text.bytes()
        .filter(u8::is_ascii_digit)
        .map(|digit| digit - b'0')
        .collect()
}

/// Shannon entropy in bits per character: how unpredictable a text looks.
pub(crate) fn entropy(text: &str) -> f64 {
    let mut counts = std::collections::HashMap::new();
    let mut total = 0_u32;
    for character in text.chars() {
        *counts.entry(character).or_insert(0_u32) += 1;
        total += 1;
    }
    if total == 0 {
        return 0.0;
    }
    let total = f64::from(total);
    counts
        .values()
        .map(|&count| {
            let share = f64::from(count) / total;
            -share * share.log2()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luhn_accepts_test_card_numbers() {
        assert!(luhn(&digits_of("4111 1111 1111 1111")));
        assert!(luhn(&digits_of("5555555555554444")));
        assert!(!luhn(&digits_of("4111 1111 1111 1112")));
    }

    #[test]
    fn cpf_checks_both_digits() {
        assert!(cpf(&digits_of("529.982.247-25")));
        assert!(!cpf(&digits_of("529.982.247-26")));
        assert!(!cpf(&digits_of("111.111.111-11")));
    }

    #[test]
    fn cnpj_checks_both_digits() {
        assert!(cnpj(&digits_of("11.222.333/0001-81")));
        assert!(!cnpj(&digits_of("11.222.333/0001-82")));
    }

    #[test]
    fn random_text_has_more_entropy_than_words() {
        assert!(entropy("k8#Lq2!vZ9@x") > entropy("aaaaaaaaaaaa"));
        assert!(entropy("") < f64::EPSILON);
    }
}
