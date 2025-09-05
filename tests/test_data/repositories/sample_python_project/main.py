#!/usr/bin/env python3
"""
Sample Python project for testing lens tools

This project contains various Python patterns and structures that
can be used to test the lens toolkit's language support.
"""

import asyncio
import json
import logging
import re
from abc import ABC, abstractmethod
from dataclasses import dataclass, field
from pathlib import Path
from typing import Dict, List, Optional, Union, Any, Callable, Awaitable
from contextlib import asynccontextmanager
import time

# Configure logging
logging.basicConfig(
    level=logging.INFO,
    format='%(asctime)s - %(name)s - %(levelname)s - %(message)s'
)
logger = logging.getLogger(__name__)


class SampleError(Exception):
    """Custom error type for demonstration."""
    
    def __init__(self, message: str, code: Optional[int] = None):
        super().__init__(message)
        self.message = message
        self.code = code

    def __str__(self) -> str:
        if self.code:
            return f"SampleError[{self.code}]: {self.message}"
        return f"SampleError: {self.message}"


@dataclass
class Config:
    """Configuration dataclass with various field types."""
    name: str = "default"
    port: int = 8080
    enabled: bool = True
    timeout_ms: Optional[int] = 5000
    features: List[str] = field(default_factory=lambda: ["logging", "metrics"])
    metadata: Dict[str, str] = field(default_factory=dict)
    
    def to_dict(self) -> Dict[str, Any]:
        """Convert configuration to dictionary."""
        return {
            "name": self.name,
            "port": self.port,
            "enabled": self.enabled,
            "timeout_ms": self.timeout_ms,
            "features": self.features,
            "metadata": self.metadata,
        }

    @classmethod
    def from_file(cls, file_path: Path) -> 'Config':
        """Load configuration from JSON file."""
        try:
            with open(file_path, 'r') as f:
                data = json.load(f)
            return cls(**data)
        except (FileNotFoundError, json.JSONDecodeError, TypeError) as e:
            raise SampleError(f"Failed to load config from {file_path}: {e}")


class Processor(ABC):
    """Abstract processor interface."""
    
    @abstractmethod
    def process(self, input_text: str) -> str:
        """Process input text synchronously."""
        pass
    
    @abstractmethod
    async def process_async(self, input_text: str) -> str:
        """Process input text asynchronously."""
        pass
    
    def validate(self, input_text: str) -> bool:
        """Validate input text."""
        return len(input_text.strip()) > 0


class TextProcessor(Processor):
    """Sample processor implementation with word counting."""
    
    def __init__(self, config: Config):
        self.config = config
        self._state: Dict[str, int] = {}
        self._lock = asyncio.Lock()
        
    def process(self, input_text: str) -> str:
        """Process text with word counting."""
        if not input_text.strip():
            raise SampleError("Input cannot be empty")
        
        words = input_text.split()
        word_counts = {}
        
        for word in words:
            cleaned_word = re.sub(r'[^\w]', '', word.lower())
            if cleaned_word:
                word_counts[cleaned_word] = word_counts.get(cleaned_word, 0) + 1
        
        # Update internal state (not thread-safe in sync version)
        for word, count in word_counts.items():
            self._state[word] = self._state.get(word, 0) + count
            
        return ' '.join(words).upper()

    async def process_async(self, input_text: str) -> str:
        """Process text asynchronously with proper state management."""
        if not input_text.strip():
            raise SampleError("Input cannot be empty")
        
        # Simulate async work
        await asyncio.sleep(0.001)
        
        words = input_text.split()
        word_counts = {}
        
        for word in words:
            cleaned_word = re.sub(r'[^\w]', '', word.lower())
            if cleaned_word:
                word_counts[cleaned_word] = word_counts.get(cleaned_word, 0) + 1
        
        # Thread-safe state update
        async with self._lock:
            for word, count in word_counts.items():
                self._state[word] = self._state.get(word, 0) + count
            
        return ' '.join(words).upper()

    async def process_with_counts(self, input_text: str) -> tuple[str, Dict[str, int]]:
        """Process text and return both result and word counts."""
        if not input_text.strip():
            raise SampleError("Input cannot be empty")
        
        words = input_text.split()
        word_counts = {}
        
        for word in words:
            cleaned_word = re.sub(r'[^\w]', '', word.lower())
            if cleaned_word:
                word_counts[cleaned_word] = word_counts.get(cleaned_word, 0) + 1
        
        async with self._lock:
            for word, count in word_counts.items():
                self._state[word] = self._state.get(word, 0) + count
        
        processed = ' '.join(words).upper()
        return processed, word_counts

    async def get_state(self) -> Dict[str, int]:
        """Get current state (word counts across all processing calls)."""
        async with self._lock:
            return self._state.copy()
    
    async def reset_state(self) -> None:
        """Reset internal state."""
        async with self._lock:
            self._state.clear()

    def validate(self, input_text: str) -> bool:
        """Validate input with additional length check."""
        return super().validate(input_text) and len(input_text) <= 1000


class BatchProcessor:
    """Batch processor for handling multiple inputs efficiently."""
    
    def __init__(self, processor: Processor, batch_size: int = 10):
        self.processor = processor
        self.batch_size = batch_size
        
    async def process_batch(self, inputs: List[str]) -> List[str]:
        """Process a batch of inputs concurrently."""
        results = []
        
        for i in range(0, len(inputs), self.batch_size):
            batch = inputs[i:i + self.batch_size]
            
            # Process batch concurrently
            tasks = [self.processor.process_async(input_text) for input_text in batch]
            batch_results = await asyncio.gather(*tasks, return_exceptions=True)
            
            # Handle exceptions
            for result in batch_results:
                if isinstance(result, Exception):
                    logger.error(f"Processing failed: {result}")
                    results.append(f"ERROR: {result}")
                else:
                    results.append(result)
                    
        return results

    async def process_with_retry(
        self,
        input_text: str,
        max_retries: int = 3,
        backoff_factor: float = 1.0
    ) -> str:
        """Process with retry logic and exponential backoff."""
        last_exception = None
        
        for attempt in range(max_retries + 1):
            try:
                return await self.processor.process_async(input_text)
            except Exception as e:
                last_exception = e
                if attempt < max_retries:
                    delay = backoff_factor * (2 ** attempt)
                    logger.warning(f"Attempt {attempt + 1} failed: {e}. Retrying in {delay}s...")
                    await asyncio.sleep(delay)
                else:
                    logger.error(f"All {max_retries + 1} attempts failed")
        
        raise last_exception or SampleError("Max retries exceeded")


# Utility functions module
class Utils:
    """Utility functions for various operations."""
    
    @staticmethod
    def filter_list(items: List[Any], predicate: Callable[[Any], bool]) -> List[Any]:
        """Filter a list by a predicate function."""
        return [item for item in items if predicate(item)]
    
    @staticmethod
    def try_map(items: List[Any], mapper: Callable[[Any], Any]) -> List[Union[Any, Exception]]:
        """Map over a list with error handling."""
        results = []
        for item in items:
            try:
                results.append(mapper(item))
            except Exception as e:
                results.append(e)
        return results
    
    @staticmethod
    async def async_retry(
        operation: Callable[[], Awaitable[Any]],
        max_attempts: int = 3,
        delay_factor: float = 1.0
    ) -> Any:
        """Retry an async operation with exponential backoff."""
        last_error = None
        
        for attempt in range(1, max_attempts + 1):
            try:
                return await operation()
            except Exception as e:
                last_error = e
                if attempt < max_attempts:
                    delay = delay_factor * attempt
                    await asyncio.sleep(delay)
        
        raise last_error or SampleError("Max attempts reached")

    @staticmethod
    def load_json_file(file_path: Path) -> Dict[str, Any]:
        """Load and parse a JSON file."""
        try:
            with open(file_path, 'r', encoding='utf-8') as f:
                return json.load(f)
        except (FileNotFoundError, json.JSONDecodeError) as e:
            raise SampleError(f"Failed to load JSON from {file_path}: {e}")

    @staticmethod
    def save_json_file(data: Dict[str, Any], file_path: Path) -> None:
        """Save data to a JSON file."""
        try:
            with open(file_path, 'w', encoding='utf-8') as f:
                json.dump(data, f, indent=2, ensure_ascii=False)
        except (OSError, TypeError) as e:
            raise SampleError(f"Failed to save JSON to {file_path}: {e}")


@asynccontextmanager
async def timed_operation(operation_name: str):
    """Context manager for timing operations."""
    start_time = time.time()
    logger.info(f"Starting operation: {operation_name}")
    
    try:
        yield
    finally:
        elapsed = time.time() - start_time
        logger.info(f"Operation '{operation_name}' completed in {elapsed:.3f}s")


async def main() -> None:
    """Main application entry point."""
    logger.info("Starting Python sample application")
    
    try:
        # Initialize configuration
        config = Config(
            name="sample-app",
            port=9090,
            features=["async", "retry", "batch"]
        )
        logger.info(f"Configuration: {config.to_dict()}")
        
        # Create processors
        processor = TextProcessor(config)
        batch_processor = BatchProcessor(processor, batch_size=5)
        
        # Sample processing
        async with timed_operation("single_processing"):
            sample_text = "Hello world! This is a sample text for processing."
            processed_result = await processor.process_async(sample_text)
            logger.info(f"Processed: {processed_result}")
        
        # Process with counts
        async with timed_operation("processing_with_counts"):
            text_with_counts = "The quick brown fox jumps over the lazy dog"
            result, counts = await processor.process_with_counts(text_with_counts)
            logger.info(f"Result: {result}")
            logger.info(f"Word counts: {counts}")
        
        # Batch processing example
        async with timed_operation("batch_processing"):
            sample_inputs = [
                "First sample text",
                "Second sample for processing", 
                "Third text example",
                "Fourth processing sample",
                "Fifth and final text"
            ]
            
            batch_results = await batch_processor.process_batch(sample_inputs)
            logger.info(f"Batch results: {batch_results}")
        
        # Retry processing example
        async with timed_operation("retry_processing"):
            retry_result = await batch_processor.process_with_retry(
                "Retry processing test",
                max_retries=2
            )
            logger.info(f"Retry result: {retry_result}")
        
        # Utility function examples
        logger.info("Testing utility functions...")
        
        numbers = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
        even_numbers = Utils.filter_list(numbers, lambda x: x % 2 == 0)
        logger.info(f"Even numbers: {even_numbers}")
        
        strings = ["hello", "world", "python", "programming"]
        lengths = Utils.try_map(strings, len)
        logger.info(f"String lengths: {lengths}")
        
        # Async retry example
        async def sample_operation() -> str:
            # This would normally be a fallible operation
            return "Success after retry"
        
        retry_result = await Utils.async_retry(sample_operation, max_attempts=3)
        logger.info(f"Async retry result: {retry_result}")
        
        # Get final state
        final_state = await processor.get_state()
        logger.info(f"Final processor state: {final_state}")
        
        logger.info("Application completed successfully")
        
    except Exception as e:
        logger.error(f"Application failed: {e}", exc_info=True)
        raise


if __name__ == "__main__":
    asyncio.run(main())