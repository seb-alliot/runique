//! The checks before anything is built: each staging, then what they need
//! of one another.
use super::RuniqueAppBuilder;
use crate::{
    config::server::secret_key_is_weak, errors::types::build_error::BuildError,
    mailer::MailerConfig, translation::t,
};

impl<P> RuniqueAppBuilder<P> {
    pub(super) fn validate(&self) -> Result<(), BuildError> {
        self.core.validate()?;
        self.config.server.validate()?;
        self.statics.validate()?;
        #[cfg(feature = "admin")]
        self.admin.validate()?;
        #[cfg(feature = "subprocess")]
        self.validate_subprocesses()?;
        self.cross_validate()
    }

    /// The TypeScript prefixes against each other and the paths Runique
    /// serves itself.
    #[cfg(feature = "subprocess")]
    fn validate_subprocesses(&self) -> Result<(), BuildError> {
        let statics = &self.config.static_files;
        #[allow(unused_mut)]
        let mut taken = vec![statics.static_url.clone(), statics.media_url.clone()];
        #[cfg(feature = "admin")]
        if self.admin.enabled {
            taken.push(self.admin.public_prefix());
        }
        crate::subprocess::staging::validate(&self.subprocesses, &taken)
    }

    fn cross_validate(&self) -> Result<(), BuildError> {
        if self.config.dev {
            return Ok(());
        }

        use crate::errors::types::build_error::{CheckError, CheckReport};

        let mut report = CheckReport::new();
        #[cfg(feature = "acme")]
        let certificate = &self.config.server.tls.certificate;
        let srv = &self.config.server;

        if secret_key_is_weak(&srv.security.secret_key) {
            report.add(
                CheckError::new(
                    "Security",
                    t(runique_i18n::keys::framework::build::error::SECRET_KEY_WEAK),
                )
                .with_suggestion(t(
                    runique_i18n::keys::framework::build::hint::SECRET_KEY_WEAK,
                )),
            );
        }

        // Without a public URL, a reset link would be built from the request's
        // `Host` header: someone asking a reset for a victim's address with
        // `Host: evil.com` would get the victim's token mailed in a link to
        // their own site.
        #[cfg(feature = "admin")]
        let admin_enabled = self.admin.enabled;
        #[cfg(not(feature = "admin"))]
        let admin_enabled = false;
        if (self.password_reset.is_some() || admin_enabled) && srv.listen.public_url.is_none() {
            report.add(
                CheckError::new(
                    "PublicUrl",
                    t(runique_i18n::keys::framework::build::error::PUBLIC_URL_MISSING),
                )
                .with_suggestion(t(
                    runique_i18n::keys::framework::build::hint::PUBLIC_URL_MISSING,
                )),
            );
        }

        // No mailer, no reset email: the page could never send its link.
        // The mailer lives in the `.env` alone. Asked of the environment
        // itself, not of the process-wide mailer another app may have set.
        let mailer_ready = MailerConfig::from_env().is_some();
        if self.password_reset.is_some() && !mailer_ready {
            report.add(
                CheckError::new(
                    "Mailer",
                    t(runique_i18n::keys::framework::build::error::MAILER_MISSING),
                )
                .with_suggestion(t(
                    runique_i18n::keys::framework::build::hint::MAILER_MISSING,
                )),
            );
        }

        #[cfg(feature = "acme")]
        if certificate.automatic {
            if certificate.domain.is_none() {
                report.add(
                    CheckError::new(
                        "ACME",
                        t(runique_i18n::keys::framework::build::error::ACME_DOMAIN_MISSING),
                    )
                    .with_suggestion(t(
                        runique_i18n::keys::framework::build::hint::ACME_DOMAIN_MISSING,
                    )),
                );
            }
            if certificate.contact_email.is_none() {
                report.add(
                    CheckError::new(
                        "ACME",
                        t(runique_i18n::keys::framework::build::error::ACME_EMAIL_MISSING),
                    )
                    .with_suggestion(t(
                        runique_i18n::keys::framework::build::hint::ACME_EMAIL_MISSING,
                    )),
                );
            }
        }

        if report.has_errors() {
            return Err(BuildError::check(report));
        }

        Ok(())
    }

    #[cfg(feature = "admin")]
    fn admin_is_ready(&self) -> bool {
        self.admin.is_ready()
    }

    #[cfg(not(feature = "admin"))]
    fn admin_is_ready(&self) -> bool {
        true
    }

    pub(super) fn all_ready(&self) -> bool {
        self.core.is_ready() && self.statics.is_ready() && self.admin_is_ready()
    }
}

#[cfg(test)]
#[path = "tests/checks.rs"]
mod tests;
