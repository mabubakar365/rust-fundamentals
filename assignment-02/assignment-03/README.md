# Assignment 3: Configure Visual Studio Code with Codespaces

## Objective
Configure GitHub Codespaces using Visual Studio Code and a Rust development container.

## Configuration

Created a `.devcontainer` directory containing `devcontainer.json`.

### Development Container

- **Base Image:** Microsoft Rust Development Container
- **Rust Analyzer:** Installed as a VS Code extension.
- **GitHub Copilot:** Installed as a VS Code extension.
- **GitHub Copilot Chat:** Installed as a VS Code extension.

## How to Use

1. Push the configuration files to GitHub.
2. Open the repository on GitHub.
3. Navigate to the Code menu and select Codespaces.
4. Create a new Codespace.
5. Wait for the development container to build.
6. Open the terminal and verify Rust installation:

```bash
rustc --version
cargo --version
```

## Outcome

Configured a reusable Rust development environment that can be launched through GitHub Codespaces with Rust Analyzer and GitHub Copilot extensions.