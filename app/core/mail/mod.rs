pub mod contracts;
pub mod drivers;
pub mod facades;
pub mod manager;
pub mod messages;
pub mod services;

pub use contracts::{MailError, MailExt, MailManagerContract, Mailer};
pub use facades::{Mail, SendableMessage};
pub use manager::{manager, MailManager};
pub use messages::MailMessage;
pub use services::MailServiceProvider;
