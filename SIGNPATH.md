# Assinatura de código (SignPath) — texto pronto

**Só use depois que a SignPath Foundation aprovar o projeto.** Antes disso, a frase
abaixo seria falsa.

## Cole no README.md (e README.en.md) e na descrição de cada Release

### Política de assinatura de código

Assinatura de código gratuita fornecida por [SignPath.io](https://signpath.io), certificado pela [SignPath Foundation](https://signpath.org).

- **Autores, revisores e aprovadores:** [te1cnico](https://github.com/te1cnico)
- **Política de privacidade:** este programa não transfere nenhuma informação para outros sistemas em rede, a menos que seja solicitado pelo usuário. A única conexão é a conferência opcional de versão nova no GitHub (pode ser desligada em Ajustes).

### Code signing policy

Free code signing provided by [SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org).

- **Authors, reviewers and approvers:** [te1cnico](https://github.com/te1cnico)
- **Privacy policy:** this program will not transfer any information to other networked systems unless specifically requested by the user. The only connection is the optional check for a new release on GitHub (it can be turned off in Settings).

## Depois da aprovação

1. Ativar autenticação em dois fatores (2FA) no GitHub e na SignPath (exigido).
2. Pedir a integração com GitHub Actions: o `compilar.yml` envia o `VideoDesk.exe` e o `VideoDesk-Setup.exe` para assinatura; cada versão precisa de aprovação manual no painel da SignPath.
3. Os metadados do `.exe` (ProductName, ProductVersion) já são gravados pelo `build.rs`.
