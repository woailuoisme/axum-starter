use super::messages::MailMessage;
use super::services::MailError;

pub trait Mailer {
    fn send(&self, message: MailMessage) -> Result<(), MailError>;
}
