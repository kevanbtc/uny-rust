# Database Proxy - Cloudflare Worker Local
FROM node:20-alpine

WORKDIR /app

# Copy package files
COPY package*.json ./
RUN npm install --production

# Copy source
COPY . .

# Expose port
EXPOSE 8787

# Start proxy
CMD ["node", "server.js"]
