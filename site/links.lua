-- Links for a doc page on the site. Run from the repository root, with the
-- page's source as pandoc's input (docs/design/2-time.md, say).
--
-- A link to another markdown file the site renders goes to its page
-- (README.md is a folder's index.html; the root README is the home page).
-- A link to any other file of the repository goes to it on GitHub, so code
-- and examples still open; the skill's files are in nippo-skill.

local REPO = "https://github.com/HerringtonDarkholme/nippo/"
local SKILL_REPO = "https://github.com/HerringtonDarkholme/nippo-skill/"
local source = PANDOC_STATE.input_files[1]

-- The markdown files the site renders, from site/build.sh.
local pages = {}
for p in (os.getenv("NIPPO_PAGES") or ""):gmatch("%S+") do pages[p] = true end

local function split(path)
  local parts = {}
  for part in path:gmatch("[^/]+") do parts[#parts + 1] = part end
  return parts
end

-- `target` relative to the folder `dir`, with . and .. resolved.
local function resolve(dir, target)
  local parts = split(dir)
  for _, part in ipairs(split(target)) do
    if part == ".." then table.remove(parts)
    elseif part ~= "." then parts[#parts + 1] = part end
  end
  return table.concat(parts, "/")
end

local function dirname(path)
  return path:match("^(.*)/[^/]*$") or ""
end

-- The page a markdown file becomes.
local function page_of(md)
  if md == "README.md" then return "index.html" end
  local html = md:gsub("README%.md$", "index.html"):gsub("%.md$", ".html")
  return html
end

-- `to` relative to the folder `from_dir`, both from the site's root.
local function relative(from_dir, to)
  local from, dest = split(from_dir), split(to)
  local i = 1
  while i <= #from and i < #dest and from[i] == dest[i] do i = i + 1 end
  local up = {}
  for _ = i, #from do up[#up + 1] = ".." end
  for j = i, #dest do up[#up + 1] = dest[j] end
  return table.concat(up, "/")
end

local here = dirname(page_of(source))

function Link(link)
  local target = link.target
  if target:match("^%a[%w+.-]*:") or target:match("^#") or target:match("^/") then
    return nil
  end
  local path, anchor = target:match("^([^#]*)(#?.*)$")
  local full = resolve(dirname(source), path)
  local is_dir = path:match("/$") ~= nil
  local md = full
  if is_dir then md = (full == "" and "" or full .. "/") .. "README.md" end
  if md == "README.md" or pages[md] then
    link.target = relative(here, page_of(md)) .. anchor
  else
    local repo = full:match("^skills/") and SKILL_REPO or REPO
    link.target = repo .. (is_dir and "tree" or "blob") .. "/main/" .. full .. anchor
  end
  return link
end

return { { Link = Link } }
