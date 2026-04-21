# rust-f-auth

Lambda Authorizer JWT do Coliseu — versão Rust.

## Descrição

Lambda AWS que serve como JWT Token Authorizer do API Gateway do Coliseu. Além de validar tokens JWT (modo authorizer), também expõe endpoints de autenticação (modo proxy):

- `POST /auth/login/resident` — login de morador
- `POST /auth/login/concierge` — login de porteiro
- `POST /auth/login/admin` — login de admin
- `GET /auth/validate/resident` — validar token de morador
- `GET /auth/validate/concierge` — validar token de porteiro
- `GET /auth/validate/admin` — validar token de admin
- `POST /auth/refresh` — renovar tokens

## Stack

- **Runtime**: Rust (stable), Lambda `provided.al2023`, arm64
- **Build**: `cargo-lambda` + Zig cross-compiler
- **Banco de dados**: MongoDB
- **Secrets**: AWS Secrets Manager (`coliseu/{env}/app`)

## Estrutura

```
app/                    # Código Rust
├── src/
│   ├── main.rs         # Entry point Lambda
│   ├── handler.rs      # Dual handler (authorizer + proxy)
│   ├── config/         # env vars, error types
│   ├── database/       # entidades e repositórios MongoDB
│   ├── dto/            # DTOs de entrada
│   ├── enums/          # status e tipos
│   ├── models/         # JWT claims
│   ├── providers/      # AWS Secrets Manager
│   ├── services/       # lógica de negócio
│   └── strategy/       # strategy pattern + roteamento
infra/terraform/        # Infraestrutura Terraform
.github/workflows/      # CI/CD GitHub Actions
```

## Deploy

| Branch    | Ambiente | Conta AWS    |
|-----------|----------|--------------|
| `develop` | HML      | 913173953684 |
| `main`    | PRD      | 340593396817 |

O CI/CD é automático via push para as branches acima.

## Variáveis de ambiente

| Variável | Descrição |
|----------|-----------|
| `APP_ENVIRONMENT` | `hml` ou `prd` |
| `AWS_SECRETS_NAME` | Nome do secret (`coliseu/hml/app`) |
| `MONGODB_DATABASE` | Nome do banco |
| `MONGODB_COLLECTION_*` | Nomes das collections |

## Secrets Manager

O secret `coliseu/{env}/app` deve conter:

```json
{
  "JWT_SECRET": "...",
  "MONGODB_URL": "mongodb+srv://..."
}
```

## Licença

GPL-3.0
