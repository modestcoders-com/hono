//! Aufbau eines ausgehenden Artikels (Kopfzeilen und Text).

use crate::db::{Channel, Profile};
use crate::nntp::OutgoingArticle;

pub struct Composed {
    pub article: OutgoingArticle,
    pub message_id: String,
    pub subject: String,
    pub date: String,
    pub parent: Option<String>,
}

/// Baut den Artikel für einen neuen Beitrag.
///
/// `message_id` und `date` werden übergeben, damit der Aufbau ohne Uhr und
/// Zufall testbar bleibt.
pub fn compose(
    channel: &Channel,
    profile: &Profile,
    subject: Option<&str>,
    body: &str,
    reply_to: Option<&str>,
    message_id: &str,
    date: &str,
) -> Result<Composed, String> {
    let body = body.trim_end();
    if body.trim().is_empty() {
        return Err("Die Nachricht ist leer".into());
    }

    let mail = profile.mail.trim();
    if mail.is_empty() {
        return Err("Bitte zuerst in den Einstellungen eine Mailadresse hinterlegen".into());
    }

    let alias = if profile.alias.trim().is_empty() {
        mail.to_string()
    } else {
        profile.alias.trim().to_string()
    };

    let parent = reply_to
        .map(|value| {
            value
                .trim()
                .trim_matches(|c| c == '<' || c == '>')
                .to_string()
        })
        .filter(|value| !value.is_empty());

    let mut subject = subject
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| format!("hono: {}", channel.display_name));

    if parent.is_some() && !subject.to_ascii_lowercase().starts_with("re:") {
        subject = format!("Re: {subject}");
    }

    let mut headers = vec![
        ("From".to_string(), format!("{alias} <{mail}>")),
        ("Newsgroups".to_string(), channel.name.clone()),
        ("Subject".to_string(), subject.clone()),
        ("Date".to_string(), date.to_string()),
        ("Message-ID".to_string(), message_id.to_string()),
        ("Organization".to_string(), "hono".to_string()),
        ("User-Agent".to_string(), "hono/0.1".to_string()),
        ("MIME-Version".to_string(), "1.0".to_string()),
        (
            "Content-Type".to_string(),
            "text/plain; charset=utf-8".to_string(),
        ),
        ("Content-Transfer-Encoding".to_string(), "8bit".to_string()),
    ];

    if let Some(parent) = &parent {
        headers.push(("In-Reply-To".to_string(), format!("<{parent}>")));
        headers.push(("References".to_string(), format!("<{parent}>")));
    }

    Ok(Composed {
        article: OutgoingArticle {
            headers,
            body: body.to_string(),
        },
        message_id: message_id.to_string(),
        subject,
        date: date.to_string(),
        parent,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn channel() -> Channel {
        Channel {
            id: 1,
            name: "alt.hono.test".into(),
            display_name: "Alt Hono Test".into(),
            description: String::new(),
            subscribed: true,
            last_article: 0,
            transport: "nntp".into(),
            scope: "group".into(),
            visibility: "public".into(),
        }
    }

    fn profile() -> Profile {
        Profile {
            alias: "Modest".into(),
            mail: "ich@example.org".into(),
            avatar: String::new(),
        }
    }

    fn header<'a>(composed: &'a Composed, name: &str) -> Option<&'a str> {
        composed
            .article
            .headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    #[test]
    fn neuer_beitrag_hat_die_noetigen_koepfe() {
        let composed = compose(
            &channel(),
            &profile(),
            None,
            "Hallo Welt\n",
            None,
            "<abc@example.org>",
            "Fri, 14 Nov 2026 12:00:00 +0000",
        )
        .unwrap();

        assert_eq!(header(&composed, "From"), Some("Modest <ich@example.org>"));
        assert_eq!(header(&composed, "Newsgroups"), Some("alt.hono.test"));
        assert_eq!(header(&composed, "Subject"), Some("hono: Alt Hono Test"));
        assert_eq!(header(&composed, "Message-ID"), Some("<abc@example.org>"));
        assert_eq!(composed.article.body, "Hallo Welt");
        assert_eq!(composed.parent, None);
        assert!(header(&composed, "In-Reply-To").is_none());
    }

    #[test]
    fn antwort_setzt_re_und_bezug() {
        let composed = compose(
            &channel(),
            &profile(),
            Some("Willkommen"),
            "Antwort",
            Some("<a11@example.org>"),
            "<abc@example.org>",
            "Fri, 14 Nov 2026 12:00:00 +0000",
        )
        .unwrap();

        assert_eq!(header(&composed, "Subject"), Some("Re: Willkommen"));
        assert_eq!(
            header(&composed, "In-Reply-To"),
            Some("<a11@example.org>")
        );
        assert_eq!(header(&composed, "References"), Some("<a11@example.org>"));
        assert_eq!(composed.parent.as_deref(), Some("a11@example.org"));
    }

    #[test]
    fn vorhandenes_re_wird_nicht_verdoppelt() {
        let composed = compose(
            &channel(),
            &profile(),
            Some("Re: schon beantwortet"),
            "Antwort",
            Some("a11@example.org"),
            "<abc@example.org>",
            "Fri, 14 Nov 2026 12:00:00 +0000",
        )
        .unwrap();

        assert_eq!(header(&composed, "Subject"), Some("Re: schon beantwortet"));
        assert_eq!(
            header(&composed, "In-Reply-To"),
            Some("<a11@example.org>"),
            "Klammern dürfen nicht doppelt entstehen"
        );
    }

    #[test]
    fn leere_mail_und_leerer_text_werden_abgelehnt() {
        let without_mail = Profile {
            alias: "Modest".into(),
            mail: "   ".into(),
            avatar: String::new(),
        };
        assert!(compose(
            &channel(),
            &without_mail,
            None,
            "Text",
            None,
            "<a@b.c>",
            "Datum"
        )
        .is_err());

        assert!(compose(
            &channel(),
            &profile(),
            None,
            "   \n ",
            None,
            "<a@b.c>",
            "Datum"
        )
        .is_err());
    }

    #[test]
    fn ohne_alias_wird_die_mail_als_absender_benutzt() {
        let without_alias = Profile {
            alias: String::new(),
            mail: "ich@example.org".into(),
            avatar: String::new(),
        };
        let composed = compose(
            &channel(),
            &without_alias,
            None,
            "Text",
            None,
            "<a@b.c>",
            "Datum",
        )
        .unwrap();

        assert_eq!(header(&composed, "From"), Some("ich@example.org <ich@example.org>"));
    }
}

#[cfg(test)]
mod wire_tests {
    use super::*;
    use crate::nntp::{NntpClient, ServerConfig, TlsMode};
    use crate::test_support;

    #[tokio::test]
    async fn posten_schickt_kopfzeilen_und_gestufften_text() {
        let server = test_support::fake_server().await;
        let config = ServerConfig {
            host: "127.0.0.1".into(),
            port: server.port,
            tls_mode: TlsMode::None,
            username: Some("tester".into()),
            password: Some("geheim".into()),
            timeout_secs: 5,
        };
        let mut client = NntpClient::connect(&config).await.unwrap();

        let channel = Channel {
            id: 1,
            name: "alt.hono.test".into(),
            display_name: "Alt Hono Test".into(),
            description: String::new(),
            subscribed: true,
            last_article: 0,
            transport: "nntp".into(),
            scope: "group".into(),
            visibility: "public".into(),
        };
        let profile = Profile {
            alias: "Modest".into(),
            mail: "ich@example.org".into(),
            avatar: String::new(),
        };

        let composed = compose(
            &channel,
            &profile,
            None,
            ".beginnt mit Punkt\nzweite Zeile",
            None,
            "<abc@example.org>",
            "Fri, 14 Nov 2026 12:00:00 +0000",
        )
        .unwrap();

        client.post(&composed.article).await.unwrap();

        let posted = server.posted.lock().unwrap().clone();
        assert_eq!(posted.len(), 1);
        let lines = &posted[0];

        assert_eq!(lines[0], "From: Modest <ich@example.org>");
        assert!(lines.contains(&"Newsgroups: alt.hono.test".to_string()));
        assert!(lines.contains(&"Subject: hono: Alt Hono Test".to_string()));
        assert!(lines.contains(&"Message-ID: <abc@example.org>".to_string()));

        // Dot-Stuffing: die Zeile geht mit zwei Punkten auf die Leitung.
        assert!(lines.contains(&"..beginnt mit Punkt".to_string()));
        assert!(lines.contains(&"zweite Zeile".to_string()));
        // Der Abschlusspunkt selbst ist kein Teil des Artikels.
        assert!(!lines.iter().any(|line| line == "."));
    }
}
