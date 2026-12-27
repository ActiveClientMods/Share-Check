//! Finds email addresses, phone numbers and account numbers by how they look.
//!
//! Logs are full of numbers and of things with an @ in them. The rules leave out what is more likely
//! something else, so a few real ones are missed.

mod account_numbers;
mod email_addresses;
mod phone_numbers;

use self::account_numbers::AccountNumbers;
use self::email_addresses::EmailAddresses;
use self::phone_numbers::PhoneNumbers;
use super::hit::Hits;

/// Finds data about people.
pub struct People {
    /// Finds email addresses.
    email_addresses: EmailAddresses,
    /// Finds account numbers.
    account_numbers: AccountNumbers,
    /// Finds phone numbers.
    phone_numbers: PhoneNumbers,
}

impl People {
    /// Prepares the search.
    ///
    /// # Errors
    ///
    /// Fails when a pattern is wrong.
    pub fn new() -> Result<Self, regex::Error> {
        Ok(Self {
            email_addresses: EmailAddresses::new()?,
            account_numbers: AccountNumbers::new()?,
            phone_numbers: PhoneNumbers::new()?,
        })
    }

    /// Adds the data about people in `text` to `hits`.
    pub fn find(&self, text: &[u8], hits: &mut Hits) {
        self.email_addresses.find(text, hits);
        // What says most about itself comes first, as an account number is checked by its own digits
        self.account_numbers.find(text, hits);
        self.phone_numbers.find(text, hits);
    }
}
