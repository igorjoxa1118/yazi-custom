use serde::Serialize;

use crate::{CleanupState, TaskSummary, custom::CustomProg, dispatch_progress, fetch::FetchProg, file::{FileProgCopy, FileProgDelete, FileProgDownload, FileProgHardlink, FileProgLink, FileProgMove, FileProgTrash, FileProgUpload}, impl_from_prog, plugin::PluginProgEntry, preload::PreloadProg, process::{ProcessProgBg, ProcessProgBlock, ProcessProgOrphan}, size::SizeProg};

pub trait Progress: Copy {
	// Выполняется ли задача или её этап очистки.
	fn running(self) -> bool;

	// Успешно ли завершилась основная задача, независимо от очистки.
	// Для задач без этапа очистки это равнозначно `success()`.
	fn cooked(self) -> bool;

	// Полностью ли завершилась задача, включая очистку, если она предусмотрена.
	fn success(self) -> bool {
		match self.cleaned() {
			None | Some(CleanupState::Success) => self.cooked(),
			Some(CleanupState::Pending | CleanupState::Failed) => false,
		}
	}

	// Полностью ли завершилась задача с ошибкой.
	//
	// Для задач с этапом сбора данных, например при подготовке файлов к копированию:
	//   ошибка при сборе данных или, если предусмотрено, при очистке — независимо от основного этапа.
	// Для задач без этапа сбора данных:
	//   ошибка при выполнении основной работы или, если предусмотрено, при очистке.
	fn failed(self) -> bool;

	// Состояние очистки, если у задачи есть такой этап; иначе `None`.
	fn cleaned(self) -> Option<CleanupState> { None }

	// Необязательное значение прогресса в процентах для отображения в интерфейсе.
	fn percent(self) -> Option<f32> { None }

	// Вспомогательный метод для задач, которые ещё выполняются или очищаются.
	fn cooking_or_cleaning(self, cooking: bool) -> bool {
		cooking || (self.cooked() && self.cleaned() == Some(CleanupState::Pending))
	}

	// Вспомогательный метод для расчёта прогресса на основе объёма работы.
	fn work_percent(self, processed: u64, workload: u64, total: u32) -> f32 {
		if self.success() {
			return 100.0;
		}

		let percent = if workload != 0 {
			processed as f32 / workload as f32 * 100.0
		} else if total != 0 {
			100.0
		} else {
			0.0
		};

		if self.running() { 99.99f32.min(percent) } else { 100.0f32.min(percent) }
	}
}

// --- TaskProg
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "kind")]
pub enum TaskProg {
	// Файловые операции
	FileCopy(FileProgCopy),
	FileMove(FileProgMove),
	FileLink(FileProgLink),
	FileHardlink(FileProgHardlink),
	FileDelete(FileProgDelete),
	FileTrash(FileProgTrash),
	FileDownload(FileProgDownload),
	FileUpload(FileProgUpload),
	// Плагины
	PluginEntry(PluginProgEntry),
	// Получение данных
	Fetch(FetchProg),
	// Предзагрузка
	Preload(PreloadProg),
	// Подсчёт размера
	Size(SizeProg),
	// Процессы
	ProcessBlock(ProcessProgBlock),
	ProcessOrphan(ProcessProgOrphan),
	ProcessBg(ProcessProgBg),
	// Пользовательские задачи
	Custom(CustomProg),
}

impl_from_prog! {
	// Файловые операции
	FileCopy(FileProgCopy), FileMove(FileProgMove), FileLink(FileProgLink), FileHardlink(FileProgHardlink), FileDelete(FileProgDelete), FileTrash(FileProgTrash), FileDownload(FileProgDownload), FileUpload(FileProgUpload),
	// Плагины
	PluginEntry(PluginProgEntry),
	// Получение данных
	Fetch(FetchProg),
	// Предзагрузка
	Preload(PreloadProg),
	// Подсчёт размера
	Size(SizeProg),
	// Процессы
	ProcessBlock(ProcessProgBlock), ProcessOrphan(ProcessProgOrphan), ProcessBg(ProcessProgBg),
	// Пользовательские задачи
	Custom(CustomProg),
}

impl From<TaskProg> for TaskSummary {
	fn from(value: TaskProg) -> Self {
		match value {
			// Файловые операции
			TaskProg::FileCopy(p) => p.into(),
			TaskProg::FileMove(p) => p.into(),
			TaskProg::FileLink(p) => p.into(),
			TaskProg::FileHardlink(p) => p.into(),
			TaskProg::FileDelete(p) => p.into(),
			TaskProg::FileTrash(p) => p.into(),
			TaskProg::FileDownload(p) => p.into(),
			TaskProg::FileUpload(p) => p.into(),
			// Плагины
			TaskProg::PluginEntry(p) => p.into(),
			// Подготовительный этап
			TaskProg::Fetch(p) => p.into(),
			TaskProg::Preload(p) => p.into(),
			TaskProg::Size(p) => p.into(),
			// Процессы
			TaskProg::ProcessBlock(p) => p.into(),
			TaskProg::ProcessOrphan(p) => p.into(),
			TaskProg::ProcessBg(p) => p.into(),
			// Пользовательские задачи
			TaskProg::Custom(p) => p.into(),
		}
	}
}

impl Progress for TaskProg {
	fn running(self) -> bool { dispatch_progress!(self, running) }

	fn cooked(self) -> bool { dispatch_progress!(self, cooked) }

	fn success(self) -> bool { dispatch_progress!(self, success) }

	fn failed(self) -> bool { dispatch_progress!(self, failed) }

	fn cleaned(self) -> Option<CleanupState> { dispatch_progress!(self, cleaned) }

	fn percent(self) -> Option<f32> { dispatch_progress!(self, percent) }
}

impl TaskProg {
	pub(crate) fn is_user(self) -> bool {
		match self {
			// Файловые операции
			Self::FileCopy(_) => true,
			Self::FileMove(_) => true,
			Self::FileLink(_) => true,
			Self::FileHardlink(_) => true,
			Self::FileDelete(_) => true,
			Self::FileTrash(_) => true,
			Self::FileDownload(_) => true,
			Self::FileUpload(_) => true,
			// Плагины
			Self::PluginEntry(_) => true,
			// Подготовительный этап
			Self::Fetch(_) => false,
			Self::Preload(_) => false,
			Self::Size(_) => false,
			// Процессы
			Self::ProcessBlock(_) => true,
			Self::ProcessOrphan(_) => true,
			Self::ProcessBg(_) => true,
			// Пользовательские задачи
			Self::Custom(_) => true,
		}
	}
}
