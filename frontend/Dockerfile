FROM node:22-slim
WORKDIR /app
COPY package.json ./
RUN npm install --no-package-lock
COPY . .
EXPOSE 5173
CMD ["npm", "run", "dev"]
