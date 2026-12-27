# Melhorias possíveis para o VideoDesk

Análise feita sobre o código da versão 1.5.0 já com as mudanças da 1.6.0. Cada item diz **onde** está no código,
**por que** vale a pena e o **esforço** (P = poucas horas, M = um dia, G = vários dias).
Nota: o arquivo "Como foi feito o VideoDesk.md" não veio dentro do ZIP; esta análise se baseia no código-fonte e no `README.md`.

## O que a versão 1.6.0 já resolveu

Idiomas (PT, EN, ES, FR, DE), tema e cor de destaque, PayPal no painel e no GitHub, aba Apps, cartão de novidades único,
link discreto no rodapé, início com o Windows ligado na primeira execução, versão e registro de mudanças (`CHANGELOG.md`)
com teste que impede esquecer algum arquivo.

## Prioridade alta (mais retorno)

1. **Assinatura digital do instalador (M).** Hoje o Windows mostra "O Windows protegeu o computador" e alguns antivírus
   marcam por engano (o `README.md` já avisa isso). Para projetos abertos existe a assinatura gratuita da SignPath Foundation;
   outra opção é o Azure Trusted Signing (pago, barato). É o que mais derruba a taxa de instalação.
2. **Atualização dentro do próprio programa (M).** `update.rs` só avisa e abre o navegador. Como o instalador é por usuário
   (sem administrador), o programa pode baixar o `VideoDesk-Setup.exe` e rodar com `/S` (silencioso). Para segurança, publicar o
   SHA-256 no `versao.txt` (o workflow já calcula o hash) e conferir antes de executar.
3. **Vídeo diferente em cada monitor (G).** `desktop.rs` reúne os monitores (`monitor_rects`) e o `Player` desenha o mesmo vídeo em todos.
   Muita gente com dois monitores pede isso. Exige um `Player` por monitor e uma escolha por tela no painel.
4. **Ordem aleatória e horários na troca automática (P/M).** `logic::next_after` só segue a ordem alfabética. Um botão
   "Aleatório" é simples; "vídeo de dia / vídeo de noite" por horário seria um diferencial.

## Desempenho e confiabilidade

5. **Não consultar o Agendador a cada abertura (P).** `system::autostart_enabled()` chama `schtasks /Query` (abre um processo)
   toda vez que o programa inicia. Guardar o resultado no `config.txt` (já existe `inicio_exe`) deixa o login mais leve e
   evita alertas de antivírus que não gostam de `schtasks` repetido.
6. **Gravar a configuração com segurança (P).** `system::save_config` usa `fs::write` direto; se o PC desligar no meio, o arquivo
   pode ficar pela metade. Gravar em `config.txt.tmp` e renomear resolve (o `Config::parse` já ignora lixo, mas perderia os dados).
7. **Pausa por janela maximizada sem varrer janelas a cada 0,5 s (M).** `desktop::desktop_is_covered` faz `EnumWindows` em cada
   passada do temporizador (`App::update_state`). Um `SetWinEventHook` (primeiro plano / minimizar / mover) avisa só quando algo muda
   e gasta menos CPU em notebooks.
8. **GIFs grandes (M).** `logic::blit` e `clear` copiam pixel por pixel na CPU a cada quadro. Para GIFs pesados, aceitar a CPU alta
   é o risco; opções: converter o GIF para MP4 na primeira vez (o MP4 usa a placa de vídeo) ou avisar "este GIF é pesado, prefira MP4".
9. **Cache de fontes no painel (P).** `panel::paint` cria e apaga uma fonte GDI (`CreateFontW`) para cada texto a cada redesenho.
   Guardar as fontes por tamanho em um mapa reduz o trabalho.
10. **Falha silenciosa do Explorer (P).** Se o Explorer reiniciar durante a troca de vídeo, o log mostra, mas a pessoa não vê. Um texto curto
    no status ("aguardando a área de trabalho") ajudaria a entender.

## Experiência e acessibilidade

11. **Leitor de tela (G).** O painel é desenhado à mão no GDI, então o Narrator não "enxerga" os botões. Para chegar a isso seria preciso
    expor UI Automation ou trocar por controles nativos. A navegação por Tab/Enter/Espaço que já existe é uma boa base.
12. **DPI por monitor (M).** `panel::show` usa `GetDpiForSystem` (escala do sistema). Ao arrastar o painel para outro monitor com escala
    diferente ele fica um pouco borrado; tratar `WM_DPICHANGED` resolve (conferir também o `res/app.manifest`).
13. **Atalhos de teclado globais (P/M).** Pausar/continuar e "próximo vídeo" por atalho (por exemplo, Ctrl+Alt+P), sem abrir o painel.
14. **Mais idiomas (P cada).** Agora é só adicionar uma coluna em `i18n.rs` e um valor em `Lang`. O teste confere se algum texto ficou vazio.
    Vale abrir uma *issue* convidando tradutores (italiano, russo, chinês, japonês).
15. **Textos do aviso do instalador (P).** O instalador já fala 5 idiomas; as páginas mudam sozinhas pelo idioma do Windows.
    Conferir uma vez cada idioma em uma máquina de teste.

## Divulgação e manutenção do projeto

16. **Notas da versão automáticas (P).** O workflow agora usa o trecho do `CHANGELOG.md` como texto da *release*. Mantenha o
    bloco `## [versão]` sempre no topo e descreva o que mudou em frases curtas.
17. **Páginas do GitHub (P).** Preencher *About* (descrição e tópicos: `wallpaper`, `windows`, `rust`, `video-wallpaper`), fixar um
    GIF curto de demonstração no topo do `README.md` e ligar as *Discussions*. Isso ajuda a ser encontrado no Google (SEO do GitHub).
18. **Verificações automáticas extras (P).** Acrescentar `cargo fmt --check` e `cargo clippy -- -D warnings` ao
    `.github/workflows/compilar.yml`, e o Dependabot para manter as *actions* atualizadas.
19. **Testes das partes do Windows (G).** `app.rs`, `panel.rs`, `system.rs`, `player.rs`, `desktop.rs` e `gif.rs` só compilam no Windows e
    não têm testes. A regra pura já mora em `logic.rs`, `hud.rs`, `i18n.rs` e `theme.rs` (testadas). Seguir esse caminho: quando uma regra nova
    surgir, escrevê-la em módulo puro.
20. **Privacidade clara (P).** Hoje o único acesso à internet é a consulta de versão. Se um dia o cartão de novidades puxar texto da internet,
    manter isso desligável e documentado.

## Sobre os anúncios dos seus apps

O desenho atual evita incomodar: nada fica fixo na tela. O LiguePC aparece (a) no cartão único após atualizar, (b) em um link
pequeno no rodapé e (c) na aba Apps. Ideias futuras, em ordem de cuidado:

- Cartão "Novidades" diferente a cada versão (um texto por versão em `i18n.rs`), para não repetir sempre o mesmo app.
- Link "Ligue seu PC de qualquer lugar" também no menu do ícone perto do relógio (um item no fim do menu).
- Medir interesse sem espionar: um endereço com `?utm_source=videodesk` nos links já mostra, no painel do Vercel, quantos vieram do VideoDesk.

## Pendências de verificação da 1.6.0

- O código específico do Windows (`app.rs`, `panel.rs`, `system.rs`) foi conferido contra a documentação da biblioteca `windows` 0.61, mas só o
  compilador do GitHub Actions (Windows) confirma de fato. Rode o workflow **Compilar VideoDesk** antes de publicar a tag.
- Conferir à mão, uma vez: o seletor de cores ("Outra cor..."), a barra de título no tema claro, o instalador em outro idioma e a primeira
  execução (o **Iniciar com o Windows** deve aparecer marcado).
- O texto dos apps (LiguePC e Jarvis) usa somente o que você descreveu. Se quiser uma descrição mais completa do Jarvis, edite `JarvisNote` em `src/i18n.rs`.
