# Naive Bayes Email Classifier (Rust)

A simple spam vs ham email classifier implemented in Rust using a bag-of-words Naive Bayes model.

## Features
- Tokenizes and normalizes email text
- Builds frequency maps for spam and ham emails
- Uses Laplace smoothing
- Classifies emails using log probabilities

## Project Structure

- `data_sample/` – small dataset for demonstration
- `test/` – sample emails for classification
- `src/` – Rust source code

## Notes

This repository includes a small sample dataset for demonstration purposes.
A larger dataset was used during development but is not included to keep the repository lightweight.

## Status

Initial version. Currently uses hardcoded paths for training and classification.
Future updates will include CLI arguments and improved structure.