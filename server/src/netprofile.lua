local N = __lemni_netprofiler or {}
__lemni_netprofiler = N
local SysTime, pairs, type, tostring, getinfo = SysTime, pairs, type, tostring, debug.getinfo

local function origin_of(src, line)
	src = src or "?"
	if src:sub(1, 1) == "@" then src = src:sub(2) end
	local where = src .. ":" .. tostring(line or 0)
	local a = src:match("^addons/([^/]+)/")
	if a then return "addon " .. a, where end
	local g = src:match("^gamemodes/([^/]+)/")
	if g then return "gamemode " .. g, where end
	if src:sub(1, 4) == "lua/" then return "lua (base and loose files)", where end
	return "engine", where
end

local function caller(level)
	for l = level, level + 6 do
		local ok, i = pcall(getinfo, l, "Sl")
		if not ok or not i then break end
		if i.what ~= "C" and i.source and i.source:sub(1, 6) ~= "=lemni" then
			return origin_of(i.source, i.currentline)
		end
	end
	return "engine", "?"
end

local function fn_origin(f)
	local ok, i = pcall(getinfo, f, "S")
	if not ok or not i then return "?", "?" end
	return origin_of(i.source, i.linedefined)
end

local function msg(name)
	local m = N.msgs[name]
	if not m then
		m = { on = 0, ob = 0, inn = 0, ib = 0, sa = nil, sw = nil, ra = nil, rw = nil, kind = "net" }
		N.msgs[name] = m
	end
	return m
end

local function pl(p)
	local s = N.players[p]
	if not s then
		local ok1, nick = pcall(p.Nick, p)
		local ok2, sid = pcall(p.SteamID, p)
		s = { name = ok1 and nick or "?", sid = ok2 and sid or "?", on = 0, ob = 0, inn = 0, ib = 0, top = {} }
		N.players[p] = s
	end
	return s
end

local function addon(a)
	local s = N.addons[a]
	if not s then s = { ob = 0, on = 0, ib = 0, inn = 0 } N.addons[a] = s end
	return s
end

local function recipients(t)
	local out = {}
	if t == nil then return out end
	if type(t) == "Player" then out[1] = t return out end
	if type(t) == "table" then
		for _, p in pairs(t) do if type(p) == "Player" then out[#out + 1] = p end end
		return out
	end
	if type(t) == "CRecipientFilter" and t.GetPlayers then
		local ok, list = pcall(t.GetPlayers, t)
		if ok and type(list) == "table" then return list end
	end
	return out
end

local function humans()
	local out = {}
	for _, p in ipairs(player.GetHumans()) do out[#out + 1] = p end
	return out
end

local function account(name, bytes, all)
	local list = {}
	for _, p in ipairs(all) do if IsValid(p) and not p:IsBot() then list[#list + 1] = p end end
	local m = msg(name)
	local n = #list
	m.on = m.on + 1
	m.ob = m.ob + bytes * n
	if m.sa then
		local a = addon(m.sa)
		a.on = a.on + 1
		a.ob = a.ob + bytes * n
	end
	for _, p in ipairs(list) do
		if IsValid(p) then
			local s = pl(p)
			s.on = s.on + 1
			s.ob = s.ob + bytes
			s.top[name] = (s.top[name] or 0) + bytes
		end
	end
end

local function start()
	if N.on then return "lemni_netprofile: already running." end
	if not net then return "lemni_netprofile: the net library is not loaded yet." end
	N.on = true
	N.t0 = SysTime()
	N.msgs, N.players, N.addons = {}, setmetatable({}, { __mode = "k" }), {}
	N.cur = nil
	N.orig = {}
	local o = N.orig
	o.Start, o.Send, o.Broadcast, o.SendOmit, o.SendPVS, o.SendPAS = net.Start, net.Send, net.Broadcast, net.SendOmit, net.SendPVS, net.SendPAS
	net.Start = function(name, ...)
		local m = msg(tostring(name))
		if not m.sa then m.sa, m.sw = caller(3) end
		N.cur = tostring(name)
		return o.Start(name, ...)
	end
	local function bytes() local ok, b = pcall(net.BytesWritten) return ok and tonumber(b) or 0 end
	net.Send = function(t, ...)
		if N.cur then account(N.cur, bytes(), recipients(t)) end
		N.cur = nil
		return o.Send(t, ...)
	end
	net.Broadcast = function(...)
		if N.cur then account(N.cur, bytes(), humans()) end
		N.cur = nil
		return o.Broadcast(...)
	end
	net.SendOmit = function(t, ...)
		if N.cur then
			local skip = {}
			for _, p in ipairs(recipients(t)) do skip[p] = true end
			local list = {}
			for _, p in ipairs(humans()) do if not skip[p] then list[#list + 1] = p end end
			account(N.cur, bytes(), list)
		end
		N.cur = nil
		return o.SendOmit(t, ...)
	end
	local function near(pos, pvs)
		local f = RecipientFilter()
		if pvs then f:AddPVS(pos) else f:AddPAS(pos) end
		local ok, list = pcall(f.GetPlayers, f)
		return ok and list or {}
	end
	net.SendPVS = function(pos, ...)
		if N.cur then account(N.cur, bytes(), near(pos, true)) end
		N.cur = nil
		return o.SendPVS(pos, ...)
	end
	net.SendPAS = function(pos, ...)
		if N.cur then account(N.cur, bytes(), near(pos, false)) end
		N.cur = nil
		return o.SendPAS(pos, ...)
	end
	__lemni_netprof_in = function(id, b, client)
		local name = util.NetworkIDToString(id)
		if not name then return end
		local m = msg(name)
		m.inn = m.inn + 1
		m.ib = m.ib + b
		if not m.ra then
			local f = net.Receivers and net.Receivers[string.lower(name)]
			if type(f) == "function" then m.ra, m.rw = fn_origin(f) end
		end
		if m.ra then
			local a = addon(m.ra)
			a.inn = a.inn + 1
			a.ib = a.ib + b
		end
		if IsValid(client) then
			local s = pl(client)
			s.inn = s.inn + 1
			s.ib = s.ib + b
		end
	end
	local PM = FindMetaTable("Player")
	o.SendLua = PM.SendLua
	if o.SendLua then
		PM.SendLua = function(p, code, ...)
			local m = msg("SendLua")
			m.kind = "lua"
			if not m.sa then m.sa, m.sw = caller(3) end
			account("SendLua", #tostring(code or "") + 4, { p })
			return o.SendLua(p, code, ...)
		end
	end
	o.BroadcastLua = BroadcastLua
	if o.BroadcastLua then
		BroadcastLua = function(code, ...)
			local m = msg("BroadcastLua")
			m.kind = "lua"
			if not m.sa then m.sa, m.sw = caller(3) end
			account("BroadcastLua", #tostring(code or "") + 4, humans())
			return o.BroadcastLua(code, ...)
		end
	end
	if umsg and umsg.Start then
		o.umsgStart, o.umsgEnd = umsg.Start, umsg.End
		umsg.Start = function(name, filter, ...)
			N.ucur = { "umsg " .. tostring(name), filter }
			local m = msg("umsg " .. tostring(name))
			m.kind = "umsg"
			if not m.sa then m.sa, m.sw = caller(3) end
			return o.umsgStart(name, filter, ...)
		end
		umsg.End = function(...)
			local u = N.ucur
			N.ucur = nil
			if u then account(u[1], 8, u[2] ~= nil and recipients(u[2]) or humans()) end
			return o.umsgEnd(...)
		end
	end
	return "lemni_netprofile: on. Counting net messages, SendLua and usermessages per message, addon and player. lemni_netprofile off prints the report."
end

local function kb(b) return string.format("%.1f", b / 1024) end

local function report(totals)
	local wall = math.max(SysTime() - (N.t0 or SysTime()), 0.001)
	local lines = {}
	local tout, tin = 0, 0
	for _, m in pairs(N.msgs) do tout = tout + m.ob tin = tin + m.ib end
	lines[#lines + 1] = "Lemni SRCDS network profile"
	lines[#lines + 1] = string.format("Duration %.1f s. Lua messages: %s KB sent (%s KB/s), %s KB received (%s KB/s)", wall, kb(tout), kb(tout / wall), kb(tin), kb(tin / wall))
	if totals and totals ~= "" then
		lines[#lines + 1] = ""
		lines[#lines + 1] = "== All traffic per player (snapshots, entities, sounds, voice, files and messages) =="
		for l in string.gmatch(totals, "[^\n]+") do lines[#lines + 1] = l end
	end
	local al = {}
	for k, a in pairs(N.addons) do al[#al + 1] = { k, a } end
	table.sort(al, function(a, b) return a[2].ob + a[2].ib > b[2].ob + b[2].ib end)
	lines[#lines + 1] = ""
	lines[#lines + 1] = "== Addons =="
	lines[#lines + 1] = string.format("%10s %8s %10s %8s  %s", "out KB", "out msgs", "in KB", "in msgs", "addon")
	for i = 1, math.min(40, #al) do
		local k, a = al[i][1], al[i][2]
		lines[#lines + 1] = string.format("%10s %8d %10s %8d  %s", kb(a.ob), a.on, kb(a.ib), a.inn, k)
	end
	local ml = {}
	for k, m in pairs(N.msgs) do ml[#ml + 1] = { k, m } end
	table.sort(ml, function(a, b) return a[2].ob > b[2].ob end)
	lines[#lines + 1] = ""
	lines[#lines + 1] = "== Sent messages (server to clients) =="
	lines[#lines + 1] = string.format("%10s %8s %8s %8s  %s", "out KB", "KB/s", "count", "avg B", "message  [sent by]")
	for i = 1, math.min(50, #ml) do
		local k, m = ml[i][1], ml[i][2]
		if m.on > 0 then
			lines[#lines + 1] = string.format("%10s %8s %8d %8d  %s  [%s, %s]", kb(m.ob), kb(m.ob / wall), m.on, math.floor(m.ob / m.on), k, m.sa or "?", m.sw or "?")
		end
	end
	table.sort(ml, function(a, b) return a[2].ib > b[2].ib end)
	lines[#lines + 1] = ""
	lines[#lines + 1] = "== Received messages (clients to server) =="
	lines[#lines + 1] = string.format("%10s %8s %8s %8s  %s", "in KB", "KB/s", "count", "avg B", "message  [received by]")
	for i = 1, math.min(50, #ml) do
		local k, m = ml[i][1], ml[i][2]
		if m.inn > 0 then
			lines[#lines + 1] = string.format("%10s %8s %8d %8d  %s  [%s, %s]", kb(m.ib), kb(m.ib / wall), m.inn, math.floor(m.ib / m.inn), k, m.ra or "no receiver", m.rw or "?")
		end
	end
	local pls = {}
	for p, s in pairs(N.players) do pls[#pls + 1] = s end
	table.sort(pls, function(a, b) return a.ob + a.ib > b.ob + b.ib end)
	lines[#lines + 1] = ""
	lines[#lines + 1] = "== Lua messages per player =="
	lines[#lines + 1] = string.format("%10s %8s %10s %8s  %s", "out KB", "out msgs", "in KB", "in msgs", "player  (top sent messages)")
	for i = 1, math.min(64, #pls) do
		local s = pls[i]
		local top = {}
		for k, b in pairs(s.top) do top[#top + 1] = { k, b } end
		table.sort(top, function(a, b) return a[2] > b[2] end)
		local tl = {}
		for j = 1, math.min(3, #top) do tl[#tl + 1] = top[j][1] .. " " .. kb(top[j][2]) .. " KB" end
		lines[#lines + 1] = string.format("%10s %8d %10s %8d  %s %s  (%s)", kb(s.ob), s.on, kb(s.ib), s.inn, s.name, s.sid, table.concat(tl, ", "))
	end
	return table.concat(lines, "\n")
end

local function stop()
	local o = N.orig or {}
	net.Start, net.Send, net.Broadcast, net.SendOmit, net.SendPVS, net.SendPAS = o.Start or net.Start, o.Send or net.Send, o.Broadcast or net.Broadcast, o.SendOmit or net.SendOmit, o.SendPVS or net.SendPVS, o.SendPAS or net.SendPAS
	__lemni_netprof_in = nil
	local PM = FindMetaTable("Player")
	if o.SendLua then PM.SendLua = o.SendLua end
	if o.BroadcastLua then BroadcastLua = o.BroadcastLua end
	if o.umsgStart then umsg.Start, umsg.End = o.umsgStart, o.umsgEnd end
	N.on = false
end

return function(arg, totals)
	arg = string.lower(tostring(arg or ""))
	if arg == "on" or arg == "1" or arg == "start" then return start(), false, true end
	if arg == "off" or arg == "0" or arg == "stop" then
		if not N.on then return "lemni_netprofile: not running (lemni_netprofile on to start).", false, false end
		local text = report(totals)
		stop()
		return text, true, false
	end
	if arg == "report" then
		if not N.on then return "lemni_netprofile: not running (lemni_netprofile on to start).", false, false end
		return report(totals), true, true
	end
	if arg == "reset" then
		if not N.on then return "lemni_netprofile: not running.", false, false end
		N.msgs, N.players, N.addons = {}, setmetatable({}, { __mode = "k" }), {}
		N.t0 = SysTime()
		return "lemni_netprofile: counters reset.", false, true
	end
	return "lemni_netprofile is " .. (N.on and "on" or "off") .. ". Usage: lemni_netprofile on | off | report | reset", false, N.on == true
end
