//! The checks before anything is built: each staging, then what they need
//! of one another.
use super::RuniqueAppBuilder;
use crate::{
    config::server::secret_key_is_weak, errors::build::BuildError, mailer::MailerConfig,
    translation::t,
};

impl<P> RuniqueAppBuilder<P> {
    pub(super) fn validate(&self) -> Result<(), BuildError> {
        self.core.validate()?;
        self.middleware.validate()?;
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
        crate::app::staging::subprocess::validate(&self.subprocesses, &taken)
    }

    fn cross_validate(&self) -> Result<(), BuildError> {
        if self.config.dev {
            return Ok(());
        }

        use crate::errors::build::{CheckError, CheckReport};

        let mut report = CheckReport::new();
        #[cfg(feature = "acme")]
        let sec = &self.config.security;
        let srv = &self.config.server;

        if secret_key_is_weak(&srv.secret_key) {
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
        if (self.password_reset.is_some() || admin_enabled) && srv.public_url.is_none() {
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
        if sec.acme_enabled {
            if sec.acme_domain.is_none() {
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
            if sec.acme_email.is_none() {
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
        self.core.is_ready()
            && self.middleware.is_ready()
            && self.statics.is_ready()
            && self.admin_is_ready()
    }
}

#[cfg(test)]
mod tests {
    use crate::{app::builder::RuniqueAppBuilder, config::RuniqueConfig};

    /// A builder whose database is set: every staging is ready.
    fn ready() -> RuniqueAppBuilder {
        let builder = RuniqueAppBuilder::new(RuniqueConfig::default());
        #[cfg(feature = "orm")]
        let builder = builder.core(|core| {
            core.with_database_config(
                crate::db::DatabaseConfig::from_url("sqlite://unused.db")
                    .unwrap()
                    .build(),
            )
        });
        builder
    }

    #[test]
    fn a_builder_with_everything_set_is_ready() {
        assert!(ready().all_ready());
        assert!(ready().admin_is_ready());
    }

    #[cfg(feature = "orm")]
    #[test]
    fn a_builder_without_database_is_not_ready() {
        let builder = RuniqueAppBuilder::new(RuniqueConfig::default());
        assert!(!builder.core.is_ready());
        assert!(builder.middleware.is_ready());
        assert!(builder.statics.is_ready());
        assert!(builder.admin_is_ready());
        assert!(!builder.all_ready());
    }

    #[cfg(feature = "admin")]
    #[test]
    fn a_disabled_admin_is_ready_whatever_its_prefix() {
        let mut builder = ready();
        builder.admin = builder.admin.path("");
        assert!(!builder.admin.enabled);
        assert!(builder.admin_is_ready());
        assert!(builder.all_ready());
    }

    #[cfg(feature = "admin")]
    #[test]
    fn an_enabled_admin_needs_a_prefix() {
        let with_prefix = ready().with_admin(|a| a.path("/admin"));
        assert!(with_prefix.admin_is_ready());
        assert!(with_prefix.all_ready());

        let without = ready().with_admin(|a| a.path(""));
        assert!(!without.admin_is_ready());
        assert!(!without.all_ready());
    }

    #[cfg(all(feature = "admin", feature = "orm"))]
    #[test]
    fn a_ready_admin_does_not_make_up_for_a_missing_database() {
        let builder =
            RuniqueAppBuilder::new(RuniqueConfig::default()).with_admin(|a| a.path("/admin"));
        assert!(builder.admin_is_ready());
        assert!(!builder.all_ready());
    }

    // Only compiled without the admin: the line that stands in for it.
    #[cfg(not(feature = "admin"))]
    #[test]
    fn without_the_admin_it_is_always_ready() {
        assert!(ready().admin_is_ready());
    }
}
