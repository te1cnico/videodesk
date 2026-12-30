# VideoDesk: vídeo animado como papel de parede no Windows 10 e 11

**Português** · [English](README.en.md)

Coloque um **vídeo MP4 ou um GIF** atrás dos ícones da área de trabalho. Leve, gratuito e em cinco idiomas.

## [⬇ Baixar o VideoDesk para Windows](../../releases/latest/download/VideoDesk-Setup.exe)

![Ilustração do painel do VideoDesk](docs/painel-1.6.2.png)

*Ilustração do painel da versão 1.6.2; as fontes podem variar um pouco no seu Windows.*

<details>
<summary>Ver mais telas (Ajustes, Apps e Apoiar)</summary>

![Aba Ajustes: idioma, tema e cor](docs/ajustes.png)
![Aba Apps do criador](docs/apps.png)
![Aba Apoiar: PIX e PayPal](docs/apoiar.png)

</details>

## O que ele faz

- Vídeo ou GIF como papel de parede, atrás dos ícones
- Várias telas: o mesmo vídeo aparece em cada monitor
- Preencher, mostrar inteiro ou esticar (o ideal é vídeo 16:9, sem cortes nem bordas pretas)
- Som opcional com controle de volume (vem desligado)
- Lista **Meus vídeos** com até 100 itens
- Troca automática entre os vídeos de uma pasta (5, 15, 30 ou 60 minutos)
- Pausa sozinho com tela bloqueada, monitor desligado ou na bateria; pausar com janela maximizada é opcional (vem desligado)
- Já vem com 6 vídeos de exemplo na lista
- Inicia junto com o Windows (já vem marcado na primeira vez; dá para desligar)
- Avisa quando há versão nova
- **Português, English, Español, Français e Deutsch** (usa o idioma do Windows; troque em **Ajustes**)
- **Tema preto (padrão), escuro ou claro** e **cor de destaque** à sua escolha

## Como instalar

1. Baixe o `VideoDesk-Setup.exe` pelo link acima e abra.
2. Se aparecer **"O Windows protegeu o computador"**, clique em **Mais informações** e em **Executar assim mesmo**.
   O aviso aparece porque o programa ainda não tem assinatura digital.
3. Avance até o fim e deixe marcado **Abrir o VideoDesk**.

Não precisa de senha de administrador.

## Como usar

1. Clique em **Escolher vídeo** ou arraste um MP4 ou GIF para dentro do painel.
2. Minimize as janelas (`Win + D`) para ver o resultado.
3. O **Iniciar com o Windows** já vem marcado, para o vídeo voltar depois de reiniciar. Desmarque se preferir.
4. Em **Ajustes** você troca o idioma, o tema e a cor.
5. Na **Troca automática**, clique em **Escolher pasta** e em **Selecionar pasta**: todos os vídeos dela entram em **Meus vídeos** e se revezam.
   Sem pasta, a troca usa a própria lista **Meus vídeos**.

Mais vídeos: https://motionbgs.com (confira os termos de uso de cada vídeo).

Um clique no ícone perto do relógio abre o painel. O botão direito abre o menu rápido.
No Windows 11 o ícone pode estar dentro da setinha `^`.

## Perguntas comuns

**O vídeo parou. Por quê?**
O topo do painel mostra o motivo, como "janela maximizada" ou "na bateria". Cada pausa automática pode ser desligada em **Opções**.

**Quais formatos funcionam?**
O recomendado é MP4 com codec H.264, ou GIF. MOV, WMV, AVI, MKV e WEBM dependem dos codecs instalados no Windows.
Vídeos H.265/HEVC precisam da extensão HEVC da Microsoft Store.

**Meu Windows é a edição N.**
Instale o **Media Feature Pack** em Recursos opcionais.

**O antivírus bloqueou.**
Programas novos e sem assinatura digital podem ser marcados por engano. Não desligue o antivírus:
avise pelo e-mail abaixo qual antivírus bloqueou e com que mensagem.

**Como desinstalar?**
Configurações do Windows > Aplicativos > Aplicativos instalados > VideoDesk > Desinstalar.

## Privacidade

O programa não coleta dados. O único acesso à internet que ele faz sozinho é consultar este GitHub
para saber se há versão nova, e isso pode ser desligado no painel.

## Como funciona por dentro

Escrito em **Rust**, usando apenas recursos do próprio Windows:

| Parte | Tecnologia |
|---|---|
| Janela atrás dos ícones | Camada da área de trabalho do Explorer (`Progman` / `WorkerW`) |
| Vídeo | Media Foundation com Direct3D 11 (decodificação pela placa de vídeo) |
| GIF | Windows Imaging Component e Direct2D |
| Início com o Windows | Agendador de Tarefas |
| Instalador | NSIS |

O instalador é compilado pelo GitHub Actions a partir deste código.

## Contato, bugs e sugestões

- E-mail: **te1cnico@gmail.com**
- Ou abra um [chamado aqui no GitHub](../../issues/new)
- Site: https://informatica-ezequiel.web.app

## Outros apps do criador

- **LiguePC**: ligue seu PC de qualquer lugar, pelo celular ou navegador (site em português, inglês e espanhol). https://poweron-rho.vercel.app
- **Jarvis**: assistente de voz offline em Rust, em português. https://github.com/te1cnico/jarvis

No VideoDesk eles aparecem só na aba **Apps** e em um link pequeno no rodapé. Depois de atualizar, um aviso
único apresenta o LiguePC; ele tem o botão **Não mostrar novamente**, e a opção também pode ser desligada em **Ajustes**.

## Apoie o criador

Gostou? O VideoDesk é gratuito. Apoie com qualquer valor:

<table>
<tr>
<td align="center"><b>PIX (Brasil)</b><br><img src="docs/pix.png" alt="QR Code PIX de Ezequiel Schuster" width="220"></td>
<td align="center"><b>PayPal</b><br><a href="https://www.paypal.com/qrcodes/p2pqrc/PBJX3EJMY9RBL"><img src="docs/paypal.png" alt="QR Code PayPal de Ezequiel Schuster" width="220"></a></td>
</tr>
</table>

- Chave PIX: `daaa8782-8873-4947-8933-a44ccd2612cc`
- PayPal: https://www.paypal.com/qrcodes/p2pqrc/PBJX3EJMY9RBL

---

© 2026 Ezequiel Schuster

## Licença

Código aberto sob a licença [MIT](LICENSE).
