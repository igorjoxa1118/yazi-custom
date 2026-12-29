use anyhow::Result;
use yazi_dds::Pubsub;
use yazi_macro::{log_if_err, render, succ, tab};
use yazi_parser::mgr::HoverForm;
use yazi_shared::{data::Data, url::UrlLike};

use crate::{Actor, Ctx};

pub struct Hover;

impl Actor for Hover {
	type Form = HoverForm;

	const NAME: &str = "hover";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let tab = tab!(cx);

		// Родительский каталог всегда должен соответствовать текущему каталогу
		if let Some(p) = &mut tab.parent {
			render!(p.repos(Some(tab.current.url.key())));
		}

		// Вернуть текущий каталог
		render!(tab.current.repos(form.key.as_ref().map(Into::into)));

		// Включить отслеживание
		if let (Some(h), Some(key)) = (tab.hovered(), form.key)
			&& h.key() == key
		{
			// `hover(Some)` вызывается после действий пользователя: создания, переименования, отображения файла и других.
			// В этот момент логично отслеживать выбранный элемент в любом случае.
			tab.current.trace = Some(key.clone());
			cx.tasks.scheduler.behavior.reset();
		}

		// Опубликовать через DDS
		let tab = tab!(cx);
		log_if_err!(Pubsub::pub_after_hover(tab.id, tab.hovered_url()));
		succ!();
	}
}
