# SysMVP, fork do Spec42 (ChristianCFranca/sysmvp)

Fork de [elan8/spec42](https://github.com/elan8/spec42) (MIT) para uma ferramenta SysML v2 com
camada de vistas própria e fiel à spec. O pilot da OMG entra só como oráculo de testes.
Este arquivo é a porta de entrada do fork; o resto do repositório segue as regras do upstream
(`AGENTS.md`, `design.md`, `DEVELOPMENT.md`).

## Regra número 1

**Nenhum PR aumenta divergência contra o pilot.** O workflow `Conformance` compara cada PR com a
linha de base versionada em `conformance/baseline/` e falha se aparecer qualquer divergência nova.
Detalhes em [`conformance/README.md`](conformance/README.md).

## Branches e remotes

| Nome | O que é |
|---|---|
| `origin` | `https://github.com/ChristianCFranca/sysmvp` (este fork) |
| `upstream` | `https://github.com/elan8/spec42` |
| `main` | branch de integração do fork: upstream + patches do fork + suíte de conformidade |

Configurar uma vez:

    git remote add upstream https://github.com/elan8/spec42.git
    git fetch upstream

## O que o fork tem a mais que o upstream

Base: `upstream/main` 94f1738 (v0.65.1, 2026-12-14).

1. Patches do Christian (antes distribuídos como diff, na extensão SysML Vistas 0.4–0.6):
   - matrizes: renderings `labelsByName`/`labelsById`/`labelsByIdAndName` e `axesByExpose` na
     biblioteca `Spec42ViewRenderings` (versão 1.0.1); `filter` e `expose X::**[...]` avaliam
     valores de metadado (`==`, `!=`, `<`, `<=`, `>`, `>=`, `and`/`or`/`not`, feature booleana);
   - compartimentos: todo elemento fechado lista membros em compartimentos (subject, actors,
     stakeholders, allocations, use cases, views, metadata...);
   - bindings: `bind` e feature value por referência desenhados como linha com `=`
     (8.2.3.13/8.2.3.17), também na action flow.
2. `conformance/`: suíte diferencial contra o pilot 0.64.0 e o ratchet no CI.
3. `.github/workflows/conformance.yml`.
4. CI sem macOS: o job `Generator policy` roda só em `windows-latest` (o Linux já é coberto
   pelos outros jobs); os runners macOS ficavam presos na fila e travavam PRs em paralelo. O
   `Release` gera um VSIX por plataforma (`sysmvp-<versão>-<alvo>.vsix`: `win32-x64`,
   `linux-x64`, `darwin-arm64`, `darwin-x64`; os dois macOS em `macos-15`) e aceita uma execução
   manual com `dry_run`, que empacota a partir de qualquer branch e não publica nada. No sync,
   manter o `ci.yml` sem macOS e o empacotamento por plataforma do `release.yml`.
5. CI mais enxuto para os PRs em paralelo (a conta grátis do GitHub roda até 20 jobs ao mesmo
   tempo, e cada push de PR dispara 17):
   - `CI` e `Conformance` têm `concurrency`: um push novo num PR cancela a execução anterior do
     mesmo PR. Execuções em `main`, agendadas e manuais nunca são canceladas.
   - o job `Zed extension build` saiu do `ci.yml` (o fork é só para VS Code); a extensão Zed
     inteira saiu depois (veja "Removido de propósito").
   No sync com o upstream, manter as duas mudanças.
6. `vendor/sysml-v2-parser`: o parser vendorizado, com as correções do fork (seção
   "Parser vendorizado" abaixo).
7. Camada de vistas própria: crate `views` (especificação da vista, `spec42/viewSpecification`,
   `spec42 diagram --format view-input`), `vscode/view-renderer` (ELK + SVG + tokens) e o painel
   `vscode/src/forkView`. Plano das frentes de diagrama em `planning/FORK_PHASE_1.md`.
8. Nomes que não resolvem são erro: `unresolved_reference`, `unresolved_type_reference` e
   `unresolved_import_target` passaram de aviso a erro (KerML 8.2.3.5; o pilot também dá erro),
   depois de zerar os falsos positivos de resolução nas suítes de conformidade. Fica aviso o
   código novo `unresolved_member_of_untyped_feature`: cadeia que para num membro de uma feature
   sem tipo declarado, tipada só pelo valor (KerML 8.3.3.3.4), quando o Spec42 não tipa a
   expressão. Detalhes em `docs/user/VALIDATION.md`.

Arquivos do upstream tocados pelos patches (onde o sync pode conflitar): `diagram_draw`
(action_flow, behavior_common, catalog, ibd_edges, layout, ortho_route, prepare, sysml_node),
`diagram_product`, `generator_api/model.rs`, `generator_protocol`, `sysml_contract/diagram.rs`,
`sysml_query/resolved_slice.rs` e, no núcleo, `sysml_resolution` (`diagram_query.rs`,
`evaluate/classify.rs`, `lower/{constraints,facts,mod}.rs`, `check/expression.rs`,
`index/elements.rs`, `model/{query/mod,render}.rs`, `model/resolver/details.rs`, `lib.rs`), mais
`config/libraries/renderings.json` e `libraries/diagram-renderings/`. A camada de vistas toca
`server/src/{cli,diagram}.rs`, `lsp_server/src/lsp_runtime/{generation,mod}.rs`,
`sysml_query/tests/architecture.rs`, `vscode/package.json`, `vscode/src/extension.ts` e os
workflows `ci.yml`/`release.yml`.

Arquivos do upstream tocados pela vendorização do parser: `Cargo.toml` (dependência por `path` e
`exclude`), `Cargo.lock`, `fuzz/Cargo.lock`, `.cargo/config.toml`, `deny.toml`,
`crates/source_identity/tests/parser_authority.rs`, `scripts/generate-textual-syntax-inventory.mjs`
e `scripts/minici.sh` (testes do parser na suíte `tests-workspace`) e `.github/workflows/ci.yml`
(baixa a BNF da release OMG que esses testes leem).

## Removido de propósito

Partes do upstream que o fork apagou. No sync, um conflito "deleted by us" num destes caminhos se
resolve sempre com `git rm <caminho>`; se o upstream mexer em algo que os usa (por exemplo
`release.yml`, `extension.ts` ou `package.json`), mantenha a remoção e leve só o resto da mudança.

| Caminho | Por quê |
|---|---|
| `zed/` e o job `build-zed-extension` do `release.yml` | o fork é só para VS Code |
| `docs-site/` e `.github/workflows/docs.yml` | o site do upstream; no fork o deploy falhava (GitHub Pages desligado) |
| `action.yml`, `.github/workflows/action-smoke.yml`, `docs/user/GITHUB-ACTION.md` | a Action baixa o binário do upstream, não o do fork |
| `vscode/src/elan8Tools/`, comandos `spec42.doc42.*` e `spec42.elan8Tools.*`, `pdfjs-dist`, `media/doc42-preview.mjs`, `scripts/stage-pdf-preview.js` | Doc42/ModelApps, produto pago da Elan8 com token da conta deles |
| `vscode/src/examples/`, comandos `spec42.examples.*`, `scripts/stage-package-content.js` | painel Examples; o VSIX não leva mais `examples/` (o submódulo fica: testes e fixtures leem) |
| `config/robot-vacuum-cleaner.json`, `scripts/fetch-robot-vacuum-cleaner.sh`, `robot_vacuum_*.rs` | teste local de um repositório vitrine da Elan8 |
| `scripts/setup-macos-vscode-qa.sh`, `scripts/update-content-submodules.ps1` | Mac e atualização dos exemplos do upstream |
| `.cursor/`, `vscode/tests/output/`, `vscode/testFixture/graph_general_view_dump.json` | arquivos que nada lia |
| `vscode/src/diagram/` (menos `createView.ts`, que foi para `src/forkView/`), a view `spec42DiagramView`, os comandos `spec42.diagram.*` (menos `open` e `showView`, que abrem o painel do SysMVP), a opção `spec42.views.showOriginal`, `scripts/build-diagram-webview.js` e os testes `diagramViewerCore`/`diagramViewProvider`/`viewRefresh` | o painel de vistas do upstream; o do SysMVP cobre Create View e exporta SVG, PNG e CSV (0.9.1). `vscode/diagram-renderer/` fica: os testes de paridade do `diagram_draw` (o SVG do `spec42 diagram`) leem os gabaritos dele |

Também são do fork, e o sync deve manter: o nome SysMVP em tudo o que o usuário vê
(`displayName`, títulos, categoria `SysMVP` dos comandos, walkthrough, mensagens, `docs/user/`; os ids
de comandos e vistas `spec42.*` ficam), o comando `sysmvp` (seção "Nome do comando" abaixo),
`brand/`, `README.md`, `vscode/README.md`, as imagens em `vscode/media/marketplace/` e
`vscode/media/walkthrough/`, o `CHANGELOG.md` (só o SysMVP; o histórico do upstream até 0.65.1 está em
`docs/history/SPEC42-CHANGELOG.md`), a identidade `ChristianCFranca.sysmvp` no `vscode/package.json`
(e no `smoke-vsix-activation.js`), a linha do fork no `LICENSE` e as seções do fork no
`THIRD_PARTY_NOTICES.md`. Os achados nos modelos da
OMG ficam numa lista só, `conformance/baseline/omg-corpus.json`, verificada em cada PR: depois de um
sync, revise as mudanças e regrave com `python3 conformance/conformance.py baseline`
(`docs/testing/OMG-CORPUS.md`). A lista do upstream, `config/omg-corpus-baseline.json`, e o
`scripts/omg-corpus-baseline.mjs` saíram do fork: não os traga de volta.

## Nome do comando

O usuário recebe o comando `sysmvp`: é o binário dentro de cada VSIX e dos arquivos
`sysmvp-cli-<versão>-<alvo>` da release, e o nome na ajuda (`crates/server/src/cli.rs`). O alvo do
Cargo continua `spec42`, para não conflitar com o upstream no CI, nos testes e nos scripts: num build
local o arquivo é `target/*/spec42`, e quem o renomeia é o `release.yml`. Os arquivos da release levam
também `spec42` como apelido (link no Linux e no macOS, `spec42.cmd` no Windows).

No sync, comando citado num texto novo do upstream que o usuário lê vira `sysmvp`; em comentário de
código, deixe como veio.

## Configurações e arquivo do projeto

As configurações do VS Code são `sysmvp.*` e o arquivo do projeto é `sysmvp.toml`. Os nomes antigos
(`spec42.*`, `sysml-language-server.*` e `spec42.toml`) continuam valendo quando o novo não está
definido. Quem decide isso: `vscode/src/settings.ts` (configurações), `project_scope.rs` do crate
`sysml_source` (arquivo) e `client_settings` do `lsp_server` (o que o cliente envia). No sync, uma
configuração nova do upstream entra como `sysmvp.*` no `vscode/package.json`, lida por `getSetting`.

Continuam com o nome `spec42`: ids de comandos e vistas, variáveis `SPEC42_*`, métodos do protocolo,
a pasta de dados e a biblioteca `Spec42ViewRenderings`.

## Parser vendorizado

O Spec42 depende do parser [elan8/sysml-v2-parser](https://github.com/elan8/sysml-v2-parser)
(MIT), um repositório separado. O fork copia o parser para `vendor/sysml-v2-parser` e o
`Cargo.toml` da raiz depende dele por `path`. Assim uma correção de parser e o lowering que a usa
entram no mesmo PR e o CI público continua funcionando sem um segundo repositório.

- `vendor/upstream.toml` guarda a revisão do upstream de onde a cópia saiu. A árvore vendorizada é
  essa revisão mais os commits do fork: `git log -- vendor/sysml-v2-parser` lista os dois.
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

Sincronizar o parser com o upstream (quando o upstream do Spec42 subir a versão do parser, ou
quando o parser corrigir algo que o fork precisa):

    git clone https://github.com/elan8/sysml-v2-parser /tmp/parser && cd /tmp/parser
    BASE=$(sed -n 's/^rev = "\(.*\)"/\1/p' <fork>/vendor/upstream.toml)
    git switch -c fork-sync $BASE
    # reaplicar os commits do fork por cima da base antiga; IMPORT é o último commit que
    # trocou a árvore inteira (importação ou sync anterior)
    IMPORT=$(git -C <fork> log -1 --format=%H -- vendor/upstream.toml)
    git -C <fork> format-patch --relative=vendor/sysml-v2-parser -o /tmp/fork-patches \
        $IMPORT..origin/main -- vendor/sysml-v2-parser
    git am /tmp/fork-patches/*.patch
    git rebase <nova rev do upstream>      # resolver conflitos aqui, com os testes do parser
    # copiar a árvore nova para o fork (sem .git, .github e planning)
    rsync -a --delete --exclude .git --exclude .github --exclude planning ./ <fork>/vendor/sysml-v2-parser/
    # no fork: atualizar rev em vendor/upstream.toml, `cargo update -p sysml-v2-parser`,
    # compilar, rodar os testes do parser, minici e conformance; um PR só

Correção de parser que o upstream aceitaria vira PR no `elan8/sysml-v2-parser` também; quando ela
voltar numa revisão nova, o sync acima a absorve sem conflito.

## Sincronizar com o upstream

`main` é compartilhado por várias frentes em paralelo, então o sync é por **merge** num branch
próprio, nunca por rebase de `main` (rebase reescreveria commits em que outros PRs se apoiam).

    git fetch upstream --tags && git fetch origin
    git push origin --tags     # o workflow Documentation lê as tags de release do upstream
    git switch -c sync/upstream-AAAA-MM-DD origin/main
    git merge --no-ff upstream/main
    # resolver conflitos; os prováveis estão na lista acima
    bash scripts/fetch-stdlib-bundle.sh && bash scripts/fetch-kpar-libraries-bundle.sh
    cargo build --release -p server
    python3 conformance/conformance.py run && python3 conformance/conformance.py compare
    python3 conformance/conformance.py check
    git push -u origin sync/upstream-AAAA-MM-DD    # e abrir PR para main

Se o upstream melhorar algo, o `check` avisa as divergências que sumiram: rode
`conformance.py baseline` e faça commit da linha de base nova no mesmo PR. Se o upstream piorar
algo, o PR de sync é o único que pode levar o rótulo `conformance-regression-accepted`, e a
descrição precisa listar cada divergência nova e o plano para ela.

Frequência sugerida: a cada release do upstream ou a cada duas semanas. O upstream faz ~250
commits por mês; quanto mais tempo sem sync, maior o conflito.

## Como trabalhar no fork

- Um PR por frente da Fase 1 (veja [`planning/FORK_PHASE_1.md`](planning/FORK_PHASE_1.md)),
  sempre contra `main` deste fork, nunca contra o upstream.
- Antes do PR: `scripts/minici.sh` (regra do upstream) e a sequência `run`/`compare`/`check`.
- Uma melhoria só conta depois de gravada: rode `baseline` e faça commit de
  `conformance/baseline/*.json` no mesmo PR. Se dois PRs mexerem na linha de base, o segundo
  regenera a dele depois do merge do primeiro (não edite o JSON à mão).
- Mudança que o upstream aceitaria (correção de núcleo pequena e geral) também vira PR/issue no
  `elan8/spec42`, para diminuir a distância do fork.
- Commits com efeito visível levam o trailer `Changelog:` (regra do `AGENTS.md`).

## Licenças

Spec42 e parser: MIT (manter o aviso de copyright). elkrs: Apache-2.0. Biblioteca padrão
embutida: LGPL-3.0. Pilot: EPL-2.0, só baixado e executado como oráculo, nunca versionado nem
traduzido para Rust.
