-- SPDX-License-Identifier: AGPL-3.0-or-later
-- Copyright (C) 2026 Agent-IX

local previous = redis.call('HMGET',KEYS[1],'at','digest')
if previous[1] and tonumber(previous[1]) >= tonumber(ARGV[1]) then return 0 end
if previous[2] ~= ARGV[2] then
    redis.call('XADD',KEYS[2],'MAXLEN','=',4096,'*','lane',ARGV[3],'observed_ms',ARGV[1],'revision',ARGV[2],'data',ARGV[4])
    local t=redis.call('TIME')
    redis.call('XTRIM',KEYS[2],'MINID','=',string.format('%.0f-0',tonumber(t[1])*1000-86400000))
    redis.call('EXPIRE',KEYS[2],86400)
end
redis.call('HSET',KEYS[1],'at',ARGV[1],'digest',ARGV[2],'guard',ARGV[5])
redis.call('EXPIRE',KEYS[1],86400)
return 1
