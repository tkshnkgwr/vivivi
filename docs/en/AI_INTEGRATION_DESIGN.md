# vivivi AI Integration Architecture Design

> [!NOTE]
> This document is an architectural design specification for fusing the traditional ViVi 3 / ViVi 4 philosophy of "high-speed text manipulation and edit prediction at the speed of thought" with the generative AI capabilities of modern Large Language Models (LLMs).

---

## 🎯 1. Vision and Core Philosophy

The defining strength of vivivi is an **ultra-lightweight, ultra-fast, keyboard-driven** text editing experience.
When integrating AI features into the editor, heavy extension-style implementations like those in VSCode—which introduce even a 1-millisecond delay to editor startup or keystroke responsiveness—go directly against vivivi's identity.

Therefore, AI integration in vivivi strictly adheres to the following **Three Core Principles**:

1. **Strict Asynchronous & Non-Blocking Execution (Zero-Latency UI)**:
   - All LLM inference requests and network communications execute exclusively in the background (separate threads / async tasks).
   - Typing and Vi command execution are never blocked under any circumstances.
2. **Natural Coexistence & Elevation of Existing Killer Assists (Hybrid Intelligence)**:
   - Rule-based high-speed features (`dabbrev`, `LexEdit`, `DynamicMacro`, `abbrev`) serve as Layer 1, while AI is seamlessly layered on top as Layer 2 (semantic inference and lookahead prediction).
3. **Local First & Privacy-Focused (Local First & Pluggable)**:
   - Standard support for local inference engines such as `llama.cpp` and `Ollama`.
   - Loosely coupled design allowing external cloud APIs (Gemini API, Claude API, OpenAI API) to be swapped via a single environment variable.

---

## 🏗️ 2. Core Features and Architecture

| Feature Category          | Command / Keybind            | Engine / Model                  | Behavior Overview                                                                          |
| :------------------------ | :--------------------------- | :------------------------------ | :----------------------------------------------------------------------------------------- |
| AI Inline Completion      | `Tab` / `Ctrl-Space`         | Local small model / Fast API    | Lookahead completion rendered in dimmed text (ghost text) based on surrounding context     |
| AI Text Transform         | `:ai <instruction>` / Visual | General reasoning model (etc.)  | Rewrites or replaces selected lines/functions in-place per natural-language instructions   |
| AI Semantic LexEdit       | `Ctrl-J` (Extended Mode)     | Lightweight / Embedding model   | Infers and suggests the "next intended edit" with high accuracy from edit/replace history  |
| AI Commit Message         | `:ai commit`                 | General reasoning model         | Analyzes `git diff` and generates a commit message following project conventions           |
| AI Code Explain & Review  | `:ai explain` / `:ai review` | Chat / Reasoning model          | Displays explanations and potential bug findings for outlines or selected code in a pane   |

---

## 🧩 3. Detailed Feature Specifications

### 3.1 AI Inline Completion (Ghost Text Completion)
- **Trigger**: Typing pause in Insert mode (200ms debounce) or `Ctrl-Space`.
- **Display**: Renders the completion candidate inline immediately after the cursor in dark gray (dimmed text).
- **Controls**:
  - `Tab`: Accept the entire suggestion
  - `Ctrl-Right`: Partially accept the suggestion word by word
  - `Esc` / other key input: Discard the suggestion and continue normal typing
- **Hybrid Completion**:
  - When `dabbrev` (words within the same buffer) has an exact match, `dabbrev` is immediately prioritized.
  - AI assists with dimmed text for multi-line code or function continuations beyond simple word completion.

### 3.2 AI Text Transform (`:ai <instruction>`)
- **Trigger**:
  - Select a range in Visual mode and run `:ai <instruction>` (e.g., `:ai refactor into an async function`, `:ai write English doc comments`)
  - Run `:ai <instruction>` in Normal mode (targets the current line or current function/block)
- **UI Behavior**:
  - While running, displays `AI processing: '<instruction>' ... (Esc to cancel)` on the bottom status line.
  - Once inference completes, replaces the target region atomically (pushed onto the Undo stack as a single action, so pressing `u` immediately rolls it back).

### 3.3 AI Semantic LexEdit (Evolution of Lexical Edit Prediction)
- **Background**:
  - The current ViVi 4-compatible `LexEditEngine` uses a deterministic algorithm based on "word character replacement rules (prefix/suffix substitution)".
- **AI Integration**:
  - AI interprets edit history such as "renamed variable `user_id` to `customer_id`", automatically detects related variables, log statements, and SQL query references within the same function, and suggests them as the next candidate via `Ctrl-J`.

### 3.4 AI Commit Message Generation (`:ai commit`)
- **Trigger**: `:ai commit` or `:aic`
- **Behavior**:
  1. Fetches `git diff --cached` (or `git diff`) in the background.
  2. Constructs a prompt tailored to the project's commit conventions (`Conventional Commits` format, prefixes, summary style).
  3. Opens the generated commit message in a temporary buffer so the user can review, tweak, and save (`:wq`) to complete the commit.

---

## 🔌 4. Backend Integration Design (Provider Layer)

```text
+--------------------------------------------------------------+
| vivivi-app (TUI)                                             |
| :----------------------------------------------------------- |
| - Key Event Interceptor     - Undo Transaction Manager       |
+--------------------------------------------------------------+
                               |
                               v (Non-blocking async channel)
+--------------------------------------------------------------+
| vivivi-ai (Crate)                                            |
| :----------------------------------------------------------- |
| - Debounce & Cancellation Engine                             |
| - Prompt Templates (Commit, Refactor, Inline)                |
+--------------------------------------------------------------+
                               |
       +-----------------------+-----------------------+
       |                                               |
       v                                               v
[ Local LLM Provider ]                       [ Cloud API Provider ]
 - Ollama (http://localhost:11434)             - Google Gemini API (GEMINI_API_KEY)
 - llama.cpp server                            - Anthropic Claude API
 - ONNX Runtime local models                   - OpenAI Compatible API
```

### Environment Variable Examples
```bash
# Using Gemini API
export GEMINI_API_KEY="your-api-key"
export VIVIVI_AI_PROVIDER="gemini"
export VIVIVI_AI_MODEL="gemini-2.5-flash"

# Using local Ollama (fully offline)
export VIVIVI_AI_PROVIDER="ollama"
export VIVIVI_AI_ENDPOINT="http://localhost:11434"
export VIVIVI_AI_MODEL="qwen2.5-coder:7b"
```

---

## 📅 5. Implementation Roadmap

1. **Phase 1 (Foundation — Completed)**:
   - Implemented the `:ai` command-line slot (argument and selected line range parsing, status display).
   - Established the architecture design.
2. **Phase 2 (External CLI/API Provider Integration)**:
   - Introduce the `vivivi-ai` module or plugin.
   - Async API client via `std::process::Command` or `reqwest` (Gemini / Ollama).
   - Full working implementation of `:ai commit` and `:ai <instruction>`.
3. **Phase 3 (Editor UI Integration)**:
   - Add ghost text (dimmed inline completion) rendering to the Ratatui drawing layer.
   - Inline acceptance via `Tab` / `Ctrl-Space`.
4. **Phase 4 (Semantic LexEdit)**:
   - High-accuracy prediction engine combining edit logs with AST analysis.
