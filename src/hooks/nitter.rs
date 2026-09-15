use std::sync::LazyLock;

use anyhow::{Context, Result};
use irc::client::prelude::*;
use regex::Regex;

static RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"https:\/\/(?:twitter|x)\.com\/(\S+?)(?:\s|$)").unwrap());

lazy_static::lazy_static! {
    static ref URL: String = std::env::var("CATINATOR_NITTER_URL").unwrap_or("https://nitter.meowing.monster/".to_string());
}

pub fn nitter(bot: &crate::Bot, msg: Message) -> Result<()> {
    if let Command::PRIVMSG(_, text) = msg.command.clone() {
        let path = RE
            .captures(&text)
            .context("failed to capture twitter url path")?
            .get(1)
            .context("failed to get path capture group")?
            .as_str();

        let url = &*URL;

        bot.send_privmsg(
            msg.response_target()
                .context("failed to get response target")?,
            format!("get cancled {url}{path}").as_str(),
        )?;
    }

    Ok(())
}
