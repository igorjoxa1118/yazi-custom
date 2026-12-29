local M = {}

function M:peek(job)
	local line = ui.Line("Удалённый файл. Скачайте его для предпросмотра"):reverse()
	ya.preview_widget(job, ui.Text(line):area(job.area):wrap(ui.Wrap.YES))
end

function M:seek() end

function M:spot(job) require("file"):spot(job) end

return M
