local cv = __lemni_cv
local ConVarMeta = FindMetaTable("ConVar")
ConVarMeta.MetaName = "ConVar"
ConVarMeta.MetaID = 27
local NAMES = setmetatable({}, { __mode = "k" })
ConVarMeta.__index = ConVarMeta
local cache = {}

function __lemni_convar(name)
	local key = name:lower()
	local o = cache[key]
	if o then return o end
	o = newproxy(false)
	debug.setmetatable(o, ConVarMeta)
	NAMES[o] = name
	cache[key] = o
	return o
end

local function get(self) return cv.__Get(NAMES[self]) end
local GENP
local u32ptr = __lemni_u32ptr
function __lemni_cvar_bind(f) u32ptr = f end
local VC = {}
local F32
local function val(self)
	local name = NAMES[self]
	if not GENP then GENP = u32ptr(cv.__GenPtr()) end
	local g = GENP[0]
	local c = VC[name]
	if c and c[1] == g then return c end
	local v, _, _, flags = cv.__Get(name)
	local text = v or ""
	local display = bit.band(flags or 0, FCVAR_NEVER_AS_STRING) ~= 0 and "FCVAR_NEVER_AS_STRING" or text
	F32 = F32 or __lemni_f32
	local num = tonumber(text:match("^%s*[-+]?%d*%.?%d+[eE]?[-+]?%d*")) or 0
	c = { g, display, F32 and F32(num) or num }
	VC[name] = c
	return c
end

function ConVarMeta:GetName() return NAMES[self] end
function ConVarMeta:GetString() return val(self)[2] end
function ConVarMeta:GetFloat() return val(self)[3] end
function ConVarMeta:GetInt() local f = self:GetFloat() return f >= 0 and math.floor(f) or math.ceil(f) end
function ConVarMeta:GetBool() return self:GetInt() ~= 0 end
function ConVarMeta:GetDefault() local _, d = get(self) return d or "" end
function ConVarMeta:GetHelpText() local _, _, h = get(self) return h or "" end
function ConVarMeta:GetFlags() local _, _, _, f = get(self) return f or 0 end
function ConVarMeta:IsFlagSet(flag) return bit.band(self:GetFlags(), flag) ~= 0 end
function ConVarMeta:GetMin() local _, _, _, _, mn = get(self) if mn == nil then return end return mn end
function ConVarMeta:GetMax() local _, _, _, _, _, mx = get(self) if mx == nil then return end return mx end
function ConVarMeta:SetString(v) cv.__Set(NAMES[self], tostring(v)) end
function ConVarMeta:SetFloat(v)
	local f32 = __lemni_f32
	v = f32(tonumber(v) or 0)
	if v == f32(self:GetFloat()) then return end
	local format = v % 1 == 0 and v >= -2147483648 and v < 2147483648 and "%.0f" or "%.6f"
	cv.__Set(NAMES[self], string.format(format, v))
end
function ConVarMeta:SetInt(v) cv.__Set(NAMES[self], tostring(math.floor(tonumber(v) or 0))) end
function ConVarMeta:SetBool(v) cv.__Set(NAMES[self], v and "1" or "0") end
function ConVarMeta:Revert() cv.__Revert(NAMES[self]) end
ConVarMeta.__tostring = function(s) return "ConVar [" .. NAMES[s] .. "]" end
do
	local raw = GetConVar_Internal
	local NEG, nneg = {}, 0
	if raw then
		GetConVar_Internal = function(name)
			if not GENP then GENP = u32ptr(cv.__GenPtr()) end
			local g = GENP[0]
			if NEG[name] == g then return nil end
			local o = raw(name)
			if o == nil and name ~= nil and name == name then
				if nneg > 4096 then NEG, nneg = {}, 0 end
				NEG[name] = g
				nneg = nneg + 1
			end
			return o
		end
	end
end
