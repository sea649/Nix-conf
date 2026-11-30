vim.cmd("compiler cargo")

local function amane(sub)
  vim.cmd("terminal amane " .. sub)
end

local function map(lhs, rhs, desc)
  vim.keymap.set("n", lhs, rhs, { desc = desc })
end

map("<leader>rd", function() amane("dev") end, "amane: dev (rebuild on save)")
map("<leader>rc", function() amane("compile --restart") end, "amane: compile + restart")
map("<leader>rr", function() amane("run") end, "amane: run compiled shell")
map("<leader>rf", function() vim.cmd("silent write | silent !rustfmt %") vim.cmd("edit!") end, "format current file")
map("<leader>rF", function() vim.cmd("silent write | silent !find src -name '*.rs' -exec rustfmt {} +") vim.cmd("checktime") end, "format all")

local has_blink, blink = pcall(require, "blink.cmp")
local capabilities = has_blink and blink.get_lsp_capabilities() or nil

local function rust_on_attach(_, buf)
  local opts = { buffer = buf }
  vim.keymap.set("n", "K", vim.lsp.buf.hover, opts)
  vim.keymap.set("n", "<leader>ra", vim.lsp.buf.rename, opts)
  vim.keymap.set("n", "<leader>ca", vim.lsp.buf.code_action, opts)
  vim.keymap.set("n", "<leader>F", function()
    vim.lsp.buf.format({ async = true })
  end, opts)
  vim.keymap.set("n", "gD", vim.lsp.buf.declaration, opts)
end

vim.lsp.config("rust_analyzer", {
  cmd = { "rust-analyzer" },
  filetypes = { "rust" },
  root_markers = { "Cargo.toml", "Cargo.lock" },
  capabilities = capabilities,
  on_attach = rust_on_attach,
  settings = {
    ["rust-analyzer"] = {
      cargo = { allFeatures = true },
      -- check = { command = "clippy" },
      inlayHints = { bindingModeHints = { enable = false } },
    },
  },
})

if vim.fn.executable("rust-analyzer") == 1 then
  vim.lsp.enable("rust_analyzer")
else
  vim.notify("rust-analyzer not on PATH; run nvim inside `devenv shell`", vim.log.levels.WARN)
end
