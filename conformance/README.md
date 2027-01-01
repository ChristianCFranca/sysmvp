# Suíte de conformidade diferencial (fork)

Compara os diagnósticos do Spec42 com os do pilot da OMG (`jupyter-sysml-kernel` 0.64.0) e
guarda as diferenças numa linha de base versionada. O CI falha se os achados de um PR forem
diferentes dos da linha de base. A regra do fork é: **nenhum PR aumenta divergência**.

## Suítes

| Suíte | Fonte | Modo | No CI |
|---|---|---|---|
| `omg-corpus` | `sysml/src` do pilot, tag `2026-10` (255 arquivos) | um workspace, e cada pasta sozinha | sim |
| `xpect` | testes Xpect `*.sysml.xt` do pilot, mesma tag (128, 49 inválidos de propósito) | um arquivo por vez | sim |
| `guide` | listagens do guia SRR v2.0 (79; 4 que dependem de outras listagens ficam fora) | um arquivo por vez | não (local) |
| `awos` | modelo AWOS v2 (10 arquivos) | um workspace | não (local) |

`guide` e `awos` são material do Christian e não entram no repositório público. Rodam só onde
`CONFORMANCE_GUIDE_DIR` e `CONFORMANCE_AWOS_DIR` apontam para as pastas; oráculo e linha de base
delas ficam em `$CONFORMANCE_LOCAL_STATE/<suíte>/` (no projeto: `fork-spec42/conformance-local/`).

## Divergências

Mesma linha ±1 conta como "pegou" (`line_tolerance` em `sources.json`).

| Tipo | Significa |
|---|---|
| `FN` | o pilot dá erro e o Spec42 não diz nada ali (falso negativo) |
| `SEV` | o pilot dá erro e o Spec42 só dá warning/info ali (pegou com severidade menor) |
| `FP_ERROR` | o Spec42 dá erro onde o pilot não diz nada (falso positivo) |
| `FP_WARNING` | o Spec42 dá warning/info onde o pilot não diz nada |
| `OWN` | um `FP_WARNING` cujo código é uma regra própria documentada (abaixo); não conta como divergência |
| `SPEC` | um `FP_ERROR` listado ocorrência por ocorrência em `spec_rules.json`: o modelo do corpus viola a spec e o pilot não checa; não conta como divergência |

Identidade de uma divergência: `(tipo, arquivo, linha, código)`. A mensagem é só informativa.
Os relatórios trazem também contagens por categoria (código do pilot para FN/SEV, código do
Spec42 para FP e OWN).

## Regras próprias (`own_rules.json`)

Avisos que o Spec42 dá de propósito e o pilot não procura: orientação de modelagem ou checagens
que o pilot não faz (dimensão de unidade). Cada entrada traz a base (cláusula ou motivo), um caso
no corpus de snapshots com `EXPECTED DIAGNOSTICS` e a evidência conferida à mão nas suítes. O
`compare` recusa entrada sem esses campos ou com caso inexistente.

Só avisos entram: um erro com o mesmo código continua `FP_ERROR`. Os achados `OWN` ficam no
relatório e na linha de base (`own_findings`). O `check` falha se um deles entrar ou sair sem estar
gravado na linha de base; o `guard` só mostra quantos mudaram. Pôr um código novo na lista é decisão de revisão do PR: confira
cada ocorrência no corpus antes.

| Código | Base |
|---|---|
| `ambiguous_imported_name` | dois `import X::*` trazem o mesmo nome; KerML 8.2.3.5.3 não escolhe, o pilot pega o primeiro calado |
| `package_shadows_library` | package do usuário com nome de package raiz da biblioteca padrão, quando uma referência que queria a biblioteca falha por causa dele (`ISQ::MassValue`, ou `MassValue` depois de `import ISQ::*`) |
| `flow_item_type_incompatible` | `flow of T` com `T` sem relação com o tipo do item na ponta, ou flow entre itens de tipos sem relação entre si (`Fuel` → `NotFuel`); a spec não tem regra porque item defs não são disjuntos |
| `framed_concern_hides_definition` | `frame concern C;` sem tipo, com um `concern def C` visível: a spec cria um concern novo com esse nome, sem ligação com a definição (8.2.2.21, `FramedConcernUsage`) |
| `duplicate_root_package` | dois packages raiz com o mesmo nome no workspace (KerML 8.2.3.5.4) |
| `unit_of_another_quantity` | unidade de outra grandeza com a mesma dimensão (`J` num torque); a spec (9.8.9.1) só exige a mesma dimensão |
| `incompatible_quantity_dimensions` | só a comparação de uma grandeza com `0` sem unidade, que a biblioteca normativa também escreve; os outros casos do código são erro |
| `flow_direction_incompatible` | duas portas conectadas que, depois da conjugação de cada uma, só recebem (ou só enviam) o mesmo item; a conexão é válida, mas nada passa por ela |
| `port_type_mismatch` | numa ponta de `interface x : I connect ...`, uma porta de tipo sem relação com o que `I` declara; a spec não tem regra porque port defs não são disjuntos (vira erro quando os dois tipos têm uma feature com o mesmo nome, KerML 8.3.2.4.5) |
| `requirement_not_satisfied` | um `satisfy` que os valores do próprio modelo contradizem (SysML 7.21.1); a spec chama isso de inconsistência que a ferramenta pode apontar (7.20), e o pilot não avalia |
| `library_unit_wrong_factor` | uso de `tonne` ou `'astronomical unit'`, que a biblioteca da OMG declara com o fator de conversão errado |
| `flow_end_direction_reversed` | um `flow` que sai de uma feature `in` ou chega a uma `out`, com a direção lida através do `~` da porta; a spec descreve o flow de uma saída para uma entrada (7.16.1), mas não tem regra que proíba o contrário |
| `subject_member_not_first` | só o aviso: um `include u { actor ... }` sem `subject`; a regra da spec vale para ele (`validateCaseUsageSubjectParameterPosition`), mas o exemplo da 7.25.3 o escreve assim |
| `include_subject_type_mismatch` | `include` de um use case cujo subject é de tipo sem relação com o do use case em volta; a 7.25.1 pede tipos compatíveis, sem regra de validação, e o pilot só vê quando o include escreve o subject |
| `redefines_enclosing_feature` | `:>> x` em que o tipo ou o use case incluído não tem `x` e a busca de nomes acha o `x` de fora: o modelo é válido, mas quase sempre é um nome errado |
| `feature_value_is_itself` | `driver = driver`: os dois nomes são a mesma feature (KerML 8.2.3.5), e o valor não diz nada |
| `interface_end_direction_reversed` | ponta de uma interface tipada (`end a : ~P`) que aponta para uma porta tipada `P`: os flows da definição naquela ponta saem de um item `in` e chegam a um `out`; a interface é válida, mas contradiz as portas |

## Violações da spec no corpus (`spec_rules.json`)

A spec é a referência; o pilot é a segunda opinião. Quando um exemplo, treinamento ou teste Xpect
da OMG viola uma regra da spec que o pilot não checa, o erro do SysMVP ali é correto. Cada
ocorrência entra em `spec_rules.json` com suíte, arquivo, linha e código exatos, e uma nota de
revisão; a entrada traz o código, o rule ID, a base na spec, um caso no corpus de snapshots e uma
reescrita conforme da mesma intenção, validada no SysMVP e no pilot. Essas ocorrências viram
`SPEC` no relatório e na linha de base (`spec_findings`). Uma ocorrência listada que deixa de
aparecer faz o `compare` falhar, então a lista não envelhece. As decisões ficam em
`docs/spec-interpretations.md`.

## Linha de base

| Suíte | Erros do pilot | Pegos (como erro) | FN | SEV | FP erro | FP warning | Próprias (OWN) | Arquivos calados | Exercícios |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| omg-corpus | 0 | 0 | 0 | 0 | 0 | 4 | 14 | 0 | |
| xpect | 254 | 251 (251) | 3 | 0 | 0 | 3 | 1 | 0 | |
| guide | 32 | 30 (30) | 2 | 0 | 0 | 1 | 2 | 0 | 9/9 |
| awos | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | |

Rodada 2 (2026-12-19), antes → depois: Xpect FN 18 → 3, SEV 90 → 2, FP erro 5 → 0, FP warning
19 → 6; corpus FP erro 3 → 1, FP warning 80 → 14; guia FN 4 → 2, SEV 14 → 0, exercícios 7/9 →
9/9. O que sobra, e as divergências aceitas de propósito, estão em
[`planning/FORK_PHASE_1.md`](../planning/FORK_PHASE_1.md).

O `main` do upstream (94f1738) sem os patches dá 259 FP warning no corpus. A diferença para
menos vem de `(as M).f` em condições de `filter` e de `expose X::**[...]`, que o núcleo do fork
passou a resolver (o membro é procurado em `M`) em vez de cair em `unsupported_package_member`,
e das regras da frente V6 alinhadas com o pilot (redefinição de ator, subject e stakeholder,
direção em porta conjugada, `perform` de case, state e calc).

## Uso

    # uma vez (rede, versões fixadas, sha256 conferido)
    python3 conformance/conformance.py fetch

    cargo build --release -p server
    python3 conformance/conformance.py run        # Spec42 em todas as suítes disponíveis
    python3 conformance/conformance.py compare    # target/conformance/report.{json,md}
    python3 conformance/conformance.py check      # falha se algo diferir da linha de base

    # depois de revisar uma mudança: grave a linha de base nova e faça commit dela
    python3 conformance/conformance.py baseline

    # comparar dois commits
    python3 conformance/conformance.py diff old/report.json target/conformance/report.json

Suítes locais (guia e AWOS):

    export CONFORMANCE_GUIDE_DIR=.../guia-srr-sysml/listings-v2
    export CONFORMANCE_AWOS_DIR=.../guia-srr-sysml/awos-model-v2
    export CONFORMANCE_LOCAL_STATE=.../fork-spec42/conformance-local

O oráculo (`oracle/*.json`) é a saída do pilot já normalizada. Só muda quando muda o pilot, o
corpus ou o driver; para regerar precisa de Java 21:

    python3 conformance/conformance.py oracle

## CI (`.github/workflows/conformance.yml`)

- **Conformance ratchet**: compila o Spec42 em release, roda `run`, `compare` e `check`, e
  publica o relatório no resumo do job e como artefato. Em PR, também roda `guard`: a linha de
  base do PR não pode ter divergência que a da base não tenha. Para aceitar uma regressão de
  propósito, o PR precisa do rótulo `conformance-regression-accepted` e de justificativa.
  O `check` falha também quando um achado some, para que ele não volte sem ninguém ver, e quando
  uma pasta do `omg-corpus` dá achados diferentes sozinha e junto das outras: um arquivo não pode
  depender de modelos que só por acaso estão abertos ao lado.
- **Pilot oracle is reproducible**: em PR que mexe em `conformance/`, toda segunda-feira e sob
  demanda, baixa o pilot (cacheado), regera o oráculo e falha se ele não bater com o versionado.

O build e os testes do upstream continuam no `ci.yml`, sem mudança.

## Licenças

O pilot é EPL-2.0. O jar é baixado do conda-forge com sha256 fixo e fica só no cache; nunca entra
no repositório. Rodá-lo como oráculo é uso, não distribuição. Os drivers em `pilot/` são código
nosso (MIT) que chama a API pública do `SysMLInteractive`; nenhum código do pilot foi copiado.
O corpus e os testes Xpect são baixados na hora (clone parcial na tag fixada) e também não entram
no repositório. Os arquivos de `oracle/` guardam só os diagnósticos que o pilot emite sobre eles.
