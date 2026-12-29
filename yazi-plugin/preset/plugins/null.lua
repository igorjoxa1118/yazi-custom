local M = {}

function M:peek(job)
	local err
	if job.mime == "null/file1-not-found" then
		local s = ya.target_family() == "windows" and "Настройте его согласно руководству по установке для Windows"
			or "Убедитесь, что программа установлена, и перезапустите Yazi"
		err = string.format("Не удалось найти `%s` для определения типа MIME файла. %s.", require("mime.local").file1_bin(), s)
	else
		err = "При определении типа MIME произошла неизвестная ошибка"
	end

	local line = ui.Line(err):reverse()
	ya.preview_widget(job, ui.Text(line):area(job.area):wrap(ui.Wrap.YES))
end

function M:seek() end

function M:spot(job) require("file"):spot(job) end

return M
