use std::collections::HashMap;
use std::{fmt, fs, io};
use std::fmt::Formatter;
use std::fs::read_dir;
use std::path::PathBuf;

fn main() -> io::Result<()>{

    let (ham_freq, ham_count, ham_emails) = build_bag("data_sample/ham")?;
    let (spam_freq, spam_count, spam_emails) = build_bag("data_sample/spam")?;

    let classification = classify_email("test/ham1.txt", ham_freq, spam_freq, ham_count, spam_count, ham_emails, spam_emails)?;

    println!("Prediction: {}", classification);

    Ok(())
}

fn build_bag(dir: &str) -> io::Result<(HashMap<String, u32>, u32, u32)> {
    let mut freq: HashMap<String, u32> = HashMap::new();
    let mut count = 0;
    let mut mail_count = 0;

    for entry in read_dir(dir)? {
        let path = entry?.path();
        if path.is_file() {
            mail_count += 1;
            add_file_to_bag(path, &mut freq);
        }
    }

    for value in freq.values() {
        count += value;
    }

    Ok((freq, count, mail_count))
}

fn add_file_to_bag(file_path: PathBuf, bag: &mut HashMap<String, u32>) {
    let content = match fs::read_to_string(file_path) {
        Ok(text) => text,
        Err(_) => return
    };

    let tokens = content.split_whitespace();

    for token in tokens {
        let normalized = token
            .to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect::<String>();

        if !normalized.is_empty() {
            *bag.entry(normalized).or_insert(0) += 1;
        }
    }
}

fn classify_email(file_path: &str, ham_freq: HashMap<String, u32>, spam_freq: HashMap<String, u32>, ham_count: u32, spam_count: u32, ham_emails: u32, spam_emails: u32) -> io::Result<EmailType> {
    let mut spam_score: f64 = 0.0;
    let mut ham_score: f64 = 0.0;

    let content = fs::read_to_string(file_path)?;
    let tokens = content.split_whitespace();

    let vocab_size: f64 = (ham_freq.len() + spam_freq.len()) as f64;

    let total_emails = (ham_emails + spam_emails) as f64;
    let prior_spam = (spam_emails as f64 / total_emails).log10();
    let prior_ham = (ham_emails as f64 / total_emails).log10();

    spam_score += prior_spam;
    ham_score += prior_ham;

    for token in tokens {
        let normalized = token
            .to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect::<String>();

        if !normalized.is_empty() {
            spam_score += ((spam_freq.get(&normalized).copied().unwrap_or(0) as f64 + 1.0) / (spam_count as f64 + vocab_size)).log10();
            ham_score += ((ham_freq.get(&normalized).copied().unwrap_or(0) as f64 + 1.0) / (ham_count as f64 + vocab_size)).log10();
        }
    }

    if spam_score > ham_score { Ok(EmailType::Spam) }
    else { Ok(EmailType::Ham) }
}

enum EmailType {
    Spam,
    Ham
}

impl fmt::Display for EmailType {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            EmailType::Spam => {write!(f, "Spam")}
            EmailType::Ham => {write!(f, "Ham")}
        }
    }
}