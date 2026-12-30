# Getting started

This chapter takes you from installing MoneyCraft to completing your first personal finance plan and exporting a report.

## Install MoneyCraft

- **Per-user Windows installer (recommended)**: run `moneycraft-0.7.0-setup.exe` from GitHub Releases (no administrator rights required).
- **Scripted install from a checkout**: run `scripts/install-craft.ps1` (add `-RegisterClients` to wire the MCP server into installed IDEs, or `-Mcpb` for Claude Desktop).
- **Portable zip / plain binaries**: unpack `moneycraft.exe` (desktop window) and `moneycraft-cli.exe` (CLI and MCP server). Verify checksums against `SHA256SUMS.txt`.

## First launch and the Welcome Screen

When you launch `moneycraft.exe`, it opens on the **Planner** (or open **Help -> Welcome Screen...** / `--welcome` at any time):

![Welcome screen in the light skin](../screenshots/welcome-light-de.png)

1. Choose **Austria (EUR)** or **USA (USD)** and select the tax year (`2026` or `2027`). Each country keeps its own saved numbers.
2. Follow the 3-step **"Make this plan yours"** checklist on the Overview (your pay, your month, your cushion and debts). Each step ticks off as soon as you replace the worked example with your own figures.
3. Click **View -> Skin** to switch between 11 skins (every skin has a dark and light partner; `Battle Console` dark is the default). Hold `Ctrl` + mouse wheel to zoom the window.

## Your first 5-minute plan

1. **Income**: enter your gross pay. Click **Use this net income in the budget** to carry your calculated take-home pay forward.
2. **Budget**: replace the example monthly needs, wants and saving amounts with your own. MoneyCraft flags immediately if planned spending exceeds net income.
3. **Safety**: set your emergency fund target and add any debts to compare payoff orders.
4. **Overview**: review the six summary tiles and the short next-steps list. Your plan saves automatically to `%LOCALAPPDATA%\moneycraft\planner.json` on this computer only.
5. **Export report**: choose **Planner -> Export report** to write a standalone HTML report to `Documents\MoneyCraft\` (or PDF/Word/Excel/DesignCraft layout when WordCraft, GridCraft or DesignCraft are installed).
