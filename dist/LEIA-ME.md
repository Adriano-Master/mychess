# Pasta `dist/`

Os downloads oficiais do MyChess **não ficam aqui**: estão na
[página de releases](https://github.com/Adriano-Master/mychess/releases)
(veja a tabela no [`README.md`](../README.md)).

Esta pasta guarda os pacotes da **primeira** alfa (0.1.0-alpha, 24/12/2026), versionados
antes de a distribuição passar a usar releases:

| Arquivo | Serve para |
|---|---|
| `MyChess-0.1.0-alpha-linux-x86_64.tar.gz` | **Não use para instalar.** Esse binário exige a glibc da máquina que o compilou (2.44) e nem inicia em outros sistemas; o pacote do Linux foi refeito em 26/12/2026 e está na release. O arquivo continua aqui porque `.github/workflows/release.yml` extrai dele a base de exemplo usada nos *seeds* (as bases não são versionadas soltas). |
| `MyChess-0.1.0-alpha-windows-x86_64.zip` | Cópia do pacote do Windows que está na release (gerado por cross-compilação e nunca executado num Windows real). |
| `SHA256SUMS.txt` | Hashes desses dois arquivos. Os hashes dos pacotes publicados estão no `SHA256SUMS.txt` da release. |

Como os pacotes são gerados: [`packaging/README.md`](../packaging/README.md).
