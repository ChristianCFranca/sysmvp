# De onde vem o SysMVP (ChristianCFranca/sysmvp)

O SysMVP nasceu do [Spec42](https://github.com/elan8/spec42), da Elan8 (MIT), na revisão 94f1738
(v0.65.1, 2026-12-14). Desde 2027-01-01 os dois seguem separados: o SysMVP não traz mais mudanças do
Spec42, e o código usa só o nome `sysmvp`. O histórico do Spec42 até 0.65.1 está em
[`docs/history/SPEC42-CHANGELOG.md`](docs/history/SPEC42-CHANGELOG.md).

As regras do repositório estão em `AGENTS.md`, `design.md` e `DEVELOPMENT.md`.

## Regra número 1

**Nenhum PR aumenta divergência contra o pilot.** O workflow `Conformance` compara cada PR com a
linha de base versionada em `conformance/baseline/` e falha se aparecer qualquer divergência nova.
Detalhes em [`conformance/README.md`](conformance/README.md). O pilot da OMG entra só como oráculo
de testes: a referência é a especificação.

## O que mudou desde o Spec42

1. Camada de vistas própria: crate `views` (especificação da vista, `sysmvp/viewSpecification`,
   `sysmvp diagram --format view-input`), `vscode/view-renderer` (ELK + SVG + tokens) e o painel
   `vscode/src/forkView`. `vscode/diagram-renderer/` fica: os testes de paridade do `diagram_draw`
   (o SVG do `sysmvp diagram`) leem os gabaritos dele.
2. Matrizes: renderings `labelsByName`/`labelsById`/`labelsByIdAndName` e `axesByExpose` na
   biblioteca `SysMVPViewRenderings`.
3. Validação mais próxima da especificação: `filter` e `expose X::**[...]` avaliam valores de
   metadado, e nomes que não resolvem são erro (KerML 8.2.3.5). Detalhes em
   [`docs/user/VALIDATION.md`](docs/user/VALIDATION.md).
4. `conformance/`: suíte diferencial contra o pilot 0.64.0 e o ratchet no CI
   (`.github/workflows/conformance.yml`). Os achados nos modelos da OMG ficam em
   `conformance/baseline/omg-corpus.json` (`docs/testing/OMG-CORPUS.md`).
5. CI enxuto: o job `Generator policy` roda só em `windows-latest`, sem macOS, porque os runners de
   macOS ficavam presos na fila. `CI` e `Conformance` cancelam a execução anterior do mesmo PR, e
   nunca cancelam execuções em `main`, agendadas ou manuais. O `Release` gera um VSIX por
   plataforma (`win32-x64`, `linux-x64`, `darwin-arm64`, `darwin-x64`) e aceita uma execução manual
   com `dry_run`, que empacota e não publica nada.
6. Saíram as partes que não servem a uma extensão só para VS Code ou que dependiam da Elan8: a
   extensão Zed, o site de documentação, a GitHub Action, as ferramentas da Elan8 (Doc42), o painel
   Examples e o painel de vistas original.

## Nomes

O nome é `sysmvp` em tudo: comando, alvo do Cargo, crates, configurações (`sysmvp.*`), arquivo do
projeto (`sysmvp.toml`), ids de comandos e vistas, métodos do protocolo, variáveis `SYSMVP_*`, ABI
dos geradores e pasta de dados. Os nomes anteriores não são aceitos. O nome Spec42 fica só onde é
crédito ou histórico; `scripts/check-product-name.mjs` confere isso no CI.

## Parser vendorizado

O parser [elan8/sysml-v2-parser](https://github.com/elan8/sysml-v2-parser) (MIT) foi copiado para
`vendor/sysml-v2-parser`, e o `Cargo.toml` da raiz depende dele por `path`. Assim uma correção de
parser e o lowering que a usa entram no mesmo PR.

- `vendor/upstream.toml` guarda a revisão de onde a cópia saiu. A árvore vendorizada é essa revisão
  mais os commits feitos aqui: `git log -- vendor/sysml-v2-parser` lista os dois.
- O parser fica fora do workspace (`exclude`), com o próprio `Cargo.lock` e as regras do
  `AGENTS.md` dele (match exaustivo, snapshot por mudança de comportamento, trailer `Breaking:`
  quando a AST muda).
- Testes do parser, rodados também por `scripts/minici.sh tests-workspace`:

      cd vendor/sysml-v2-parser
      bash scripts/fetch-sysml-v2-release.sh   # uma vez: BNF da release OMG fixada
      cargo test
      cargo snapshot check      # fixtures em tests/snapshots/

- Fixture nova: escreva `tests/snapshots/sysml/<nome>.md` com `# META` e `# SOURCE`, rode
  `cargo snapshot update --fixture tests/snapshots/sysml/<nome>.md` e revise o resultado.

## Linha de base de conformidade

- Antes do PR: a sequência `run`/`compare`/`check` de `conformance/conformance.py`.
- Uma melhoria só conta depois de gravada: rode `baseline` e faça commit de
  `conformance/baseline/*.json` no mesmo PR. Se dois PRs mexerem na linha de base, o segundo
  regenera a dele depois do merge do primeiro (não edite o JSON à mão).
- Commits com efeito visível levam o trailer `Changelog:` (regra do `AGENTS.md`).

## Licenças

Spec42 e parser: MIT (manter o aviso de copyright). elkrs: Apache-2.0. Biblioteca padrão
embutida: LGPL-3.0. Pilot: EPL-2.0, só baixado e executado como oráculo, nunca versionado nem
traduzido para Rust.
