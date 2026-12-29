use anyhow::Result;
use yazi_fs::{FilesOp, file::File};
use yazi_macro::{act, render, succ};
use yazi_parser::mgr::RevealForm;
use yazi_shared::{data::Data, url::UrlLike};

use crate::{Actor, Ctx};

pub struct Reveal;

impl Actor for Reveal {
	type Form = RevealForm;

	const NAME: &str = "reveal";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let Some((trail, child)) = form.target.pair() else { succ!() };

		// Перейти в каталог, содержащий путь
		act!(mgr:cd, cx, (trail, form.source))?;

		// Попытаться перейти к вложенному файлу
		let tab = cx.tab_mut();
		render!(tab.current.hover(child));

		// Если вложенный файл не удалось выбрать, значит, он не существует;
		// создать фиктивный файл
		if !form.no_dummy && tab.hovered().is_none_or(|f| f.key() != child) {
			let op = FilesOp::Creating(trail.into(), vec![File::from_dummy(&form.target, None)]);
			tab.current.update_pub(tab.id, op);
		}

		// Теперь можно безопасно выбрать целевой файл
		act!(mgr:hover, cx, Some(child.into()))?;

		act!(mgr:peek, cx)?;
		act!(mgr:watch, cx).ok();
		succ!();
	}
}
